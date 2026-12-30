use app::actions;
use app::models::{
    DepositOutcome, MovementKind, Order, PaymentMethod, Product, STORE_TIMEZONE, Sale, SaleItem, Settings, Shift,
    ShiftKind, StockMovement, User,
};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

#[laravel::test]
async fn karyawan_take_an_order_and_its_cash_deposit_goes_in_their_drawer(app: Application) -> laravel::Result<()> {
    let mut settings = Settings::current().await?;
    update!(settings {
        tax_percent: 10_u32,
        max_discount_percent: 5_u32,
    })
    .await?;
    app.travel_to(store_time(21, 10, 0));
    let karyawan = User::factory().on_shift().create().await?;
    let parsel = create!(Product::factory().paket() { price: 275_000 }).await?;
    let jeruk = create!(Product::factory() {
        price: 20_000,
        wholesale_price: 18_000,
        wholesale_min_gram: 5_000,
    })
    .await?;

    // Parsel 550.000 less 10.000, and 5 kg of jeruk at the wholesale price, plus 10% tax.
    let order = take_order(
        &app,
        &karyawan,
        json!({
            "customer_name": "Bu Sari",
            "phone": "0812 3456 7890",
            "pickup_on": "2026-12-24",
            "note": "Pita merah",
            "items": [
                { "product_id": parsel.id, "quantity": 2, "discount": 10_000 },
                { "product_id": jeruk.id, "quantity": 5_000 },
            ],
            "deposit": 200_000,
            "deposit_method": "cash",
        }),
    )
    .await?;

    let shift = open_shift_of(&karyawan).await?;
    assert_eq!(order.total, 693_000);
    assert_eq!(order.tax, 63_000);
    assert_eq!(order.deposit, 200_000);
    assert_eq!(order.deposit_method, Some(PaymentMethod::Cash));
    assert_eq!(order.shift_id, Some(shift.id));
    assert_eq!(order.items().await?[1].price, 18_000);
    assert_eq!(shift.expected_cash().await?, 200_000);
    // Nothing is sold until it's picked up.
    assert_eq!(Product::find_or_fail(parsel.id).await?.stock, 0);
    app.get("/")
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .equals("transactions", 0)
        .equals("payments.cash", 200_000)
        .equals("payments.deposits", 200_000);

    app.get(format!("/orders/{}", order.id))
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .component("Orders/Show")
        .equals("order.phone", "0812 3456 7890")
        .has_count("items", 2)
        .equals("pickup", Value::Null);
    let other = User::factory().on_shift().create().await?;
    app.get(format!("/orders/{}", order.id))
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("order.phone", Value::Null);

    Ok(())
}

#[laravel::test]
async fn a_picked_up_order_sells_at_its_ordered_prices(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let mut parsel = create!(Product::factory().paket() {
        price: 275_000,
        stock: 3,
        avg_cost: 190_000,
    })
    .await?;
    let order = take_order(&app, &pemilik, order_of(&parsel, 2, 100_000, "transfer")).await?;
    update!(parsel { price: 300_000 }).await?;

    app.travel_to(store_time(23, 9, 0));
    let karyawan = User::factory().on_shift().create().await?;
    let response = app
        .post(format!("/orders/{}/pickups", order.id))
        .acting_as(&karyawan)
        .json(json!({ "payment_method": "cash", "paid_amount": 500_000 }))
        .await;

    let sale = Sale::query().first_or_fail().await?;
    response.assert_redirect_to(format!("/sales/{}", sale.id));
    assert_eq!(sale.order_id, Some(order.id));
    assert_eq!(sale.total, 550_000);
    assert_eq!(sale.deposit, 100_000);
    assert_eq!(sale.payment_method, PaymentMethod::Cash);
    assert_eq!(sale.paid_amount, 500_000);
    assert_eq!(sale.change_amount, 50_000);
    let item = SaleItem::query()
        .filter(SaleItem::sale_id.eq(sale.id))
        .first_or_fail()
        .await?;
    assert_eq!((item.price, item.subtotal), (275_000, 550_000));
    assert_eq!(Product::find_or_fail(parsel.id).await?.stock, 1);
    let sold = StockMovement::query()
        .filter(StockMovement::sale_id.eq(sale.id))
        .first_or_fail()
        .await?;
    assert_eq!((sold.kind, sold.cost), (MovementKind::Terjual, -380_000));
    // Only what was paid today goes in the drawer.
    assert_eq!(open_shift_of(&karyawan).await?.expected_cash().await?, 450_000);

    app.get("/reports?period=hari&date=2026-12-23")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 550_000)
        .equals("total.transactions", 1)
        .equals("payments.cash", 450_000)
        .equals("payments.deposits_used", 100_000);
    app.get("/reports?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 0)
        .equals("payments.transfer", 100_000)
        .equals("payments.deposits", 100_000);
    // Karyawan open only their own sales, so others see when it was picked up but not the sale.
    let other = User::factory().on_shift().create().await?;
    app.get("/orders?status=diambil")
        .acting_as(&other)
        .await
        .assert_inertia()
        .component("Orders/Index")
        .has_count("orders", 1)
        .equals("orders.0.picked_up_at", sale.created_at)
        .missing("orders.0.pickup");
    app.get(format!("/orders/{}", order.id))
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .equals("pickup.number", sale.number.as_str());
    app.get(format!("/orders/{}", order.id))
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("is_waiting", false)
        .equals("pickup", json!(null));

    app.post(format!("/orders/{}/pickups", order.id))
        .acting_as(&karyawan)
        .json(json!({ "payment_method": "cash", "paid_amount": 500_000 }))
        .await
        .assert_invalid(&["order"]);
    assert_eq!(Sale::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_delivered_order_charges_an_ongkir_that_is_not_fruit_sold(app: Application) -> laravel::Result<()> {
    let mut settings = Settings::current().await?;
    update!(settings { tax_percent: 10_u32 }).await?;
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let parsel = create!(Product::factory().paket() {
        price: 275_000,
        stock: 3,
        avg_cost: 190_000,
    })
    .await?;
    let delivered = |changes: Value| {
        let mut input = order_of(&parsel, 1, 100_000, "transfer");
        merge(
            &mut input,
            json!({
                "delivery": true,
                "delivery_address": "Jl. Melati 5, RT 03",
                "phone": "0812 1111 2222",
                "delivery_time": "sekitar 10.00",
                "shipping_fee": 15_000,
            }),
        );
        merge(&mut input, changes);
        input
    };

    // The courier needs where to go and whom to call.
    for (field, changes) in [
        ("delivery_address", json!({ "delivery_address": " " })),
        // As the order form sends it.
        ("delivery_address", json!({ "delivery": "1", "delivery_address": null })),
        ("phone", json!({ "phone": null })),
        ("shipping_fee", json!({ "shipping_fee": 1_000_001 })),
    ] {
        app.post("/orders")
            .acting_as(&pemilik)
            .json(delivered(changes))
            .await
            .assert_invalid(&[field]);
    }
    assert_eq!(Order::query().count().await?, 0);

    let order = take_order(&app, &pemilik, delivered(json!({}))).await?;
    // Rp275.000 and 10% tax, then the ongkir, which isn't taxed.
    assert!(order.is_delivery);
    assert_eq!(
        (order.total, order.tax, order.shipping_fee, order.rest()),
        (317_500, 27_500, 15_000, 217_500)
    );
    assert_eq!(order.delivery_address.as_deref(), Some("Jl. Melati 5, RT 03"));
    assert_eq!(order.delivery_time.as_deref(), Some("sekitar 10.00"));

    // An order picked up keeps no address or ongkir.
    let mut picked_up = order_of(&parsel, 1, 0, "");
    merge(
        &mut picked_up,
        json!({ "delivery": "0", "delivery_address": "Jl. Mawar", "delivery_time": "pagi", "shipping_fee": 5_000 }),
    );
    let picked_up = take_order(&app, &pemilik, picked_up).await?;
    assert!(!picked_up.is_delivery);
    assert_eq!(
        (
            picked_up.delivery_address,
            picked_up.delivery_time,
            picked_up.shipping_fee,
            picked_up.total
        ),
        (None, None, 0, 302_500)
    );
    // The DP may cover the ongkir too.
    let paid_in_full = take_order(&app, &pemilik, delivered(json!({ "deposit": 317_500 }))).await?;
    assert_eq!((paid_in_full.deposit, paid_in_full.rest()), (317_500, 0));

    // The address is as private as the phone: karyawan who didn't take the order go by the paper.
    app.travel_to(store_time(23, 11, 0));
    let karyawan = User::factory().on_shift().create().await?;
    app.get(format!("/orders/{}", order.id))
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .equals("order.is_delivery", true)
        .equals("order.delivery_address", Value::Null)
        .equals("order.phone", Value::Null)
        .equals("order.delivery_time", "sekitar 10.00")
        .equals("order.shipping_fee", 15_000);
    app.get(format!("/orders/{}", order.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("order.delivery_address", "Jl. Melati 5, RT 03");

    // The courier brings back what was left to pay, ongkir included.
    pick_up(
        &app,
        &karyawan,
        &order,
        json!({ "payment_method": "cash", "paid_amount": 220_000 }),
    )
    .await
    .assert_redirect();
    let sale = Sale::query().first_or_fail().await?;
    assert_eq!(
        (sale.total, sale.shipping_fee, sale.change_amount),
        (317_500, 15_000, 2_500)
    );
    assert_eq!(open_shift_of(&karyawan).await?.expected_cash().await?, 217_500);

    // Rp302.500 of fruit less Rp27.500 tax and Rp190.000 cost, and the ongkir on top.
    app.get("/reports?period=hari&date=2026-12-23")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 302_500)
        .equals("total.shipping_fees", 15_000)
        .equals("total.profit", 100_000)
        .equals("payments.cash", 217_500)
        .equals("hourly.hours.0.sales", 302_500)
        .equals("cashiers.0.sales", 302_500);

    Ok(())
}

#[laravel::test]
async fn an_order_checks_its_deposit_and_pickup_day(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let karyawan = User::factory().on_shift().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = create!(Product::factory().paket() { price: 100_000 }).await?;
    let old = create!(Product::factory().inactive() { price: 100_000 }).await?;

    for (changes, field) in [
        (json!({ "deposit": 100_500, "deposit_method": "cash" }), "deposit"),
        (json!({ "deposit": 50_000 }), "deposit_method"),
        (json!({ "pickup_on": "2026-12-20" }), "pickup_on"),
        (
            json!({ "items": [{ "product_id": parsel.id, "quantity": 1, "discount": 1 }] }),
            "items",
        ),
        (
            json!({ "items": [{ "product_id": old.id, "quantity": 1 }] }),
            "items.0.product_id",
        ),
    ] {
        let mut input = order_of(&parsel, 1, 0, "cash");
        merge(&mut input, changes);
        app.post("/orders")
            .acting_as(&karyawan)
            .json(input)
            .await
            .assert_invalid(&[field]);
    }

    // Cash goes in a drawer, so pemilik need a shift for it. QRIS doesn't.
    app.post("/orders")
        .acting_as(&pemilik)
        .json(order_of(&parsel, 1, 50_000, "cash"))
        .await
        .assert_invalid(&["deposit_method"]);
    let order = take_order(&app, &pemilik, order_of(&parsel, 1, 50_000, "qris")).await?;
    assert_eq!(order.shift_id, None);
    assert_eq!(Order::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn picking_up_checks_what_is_left_to_pay(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().on_shift().create().await?;
    let parsel = create!(Product::factory().paket() { price: 100_000, stock: 5 }).await?;
    let unpaid = take_order(&app, &karyawan, order_of(&parsel, 1, 0, "cash")).await?;

    // A pickup is a sale, so it needs a shift.
    pick_up(&app, &pemilik, &unpaid, json!({ "payment_method": "qris" }))
        .await
        .assert_invalid(&["order"]);
    pick_up(&app, &karyawan, &unpaid, json!({}))
        .await
        .assert_invalid(&["payment_method"]);
    pick_up(
        &app,
        &karyawan,
        &unpaid,
        json!({ "payment_method": "cash", "paid_amount": 99_500 }),
    )
    .await
    .assert_invalid(&["paid_amount"]);
    pick_up(&app, &karyawan, &unpaid, json!({ "payment_method": "qris" }))
        .await
        .assert_redirect();
    assert_eq!(Sale::query().first_or_fail().await?.payment_method, PaymentMethod::Qris);

    // Paid in full ahead, there is nothing left to pay.
    let paid = take_order(&app, &karyawan, order_of(&parsel, 1, 100_000, "transfer")).await?;
    pick_up(&app, &karyawan, &paid, json!({})).await.assert_redirect();
    let sale = Sale::query().filter(Sale::order_id.eq(paid.id)).first_or_fail().await?;
    assert_eq!((sale.deposit, sale.paid_amount, sale.change_amount), (100_000, 0, 0));
    assert_eq!(sale.payment_method, PaymentMethod::Transfer);

    Ok(())
}

#[laravel::test]
async fn voiding_a_pickup_puts_the_order_back_to_wait(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().on_shift().create().await?;
    let parsel = create!(Product::factory().paket() { price: 100_000, stock: 5 }).await?;
    let order = take_order(&app, &karyawan, order_of(&parsel, 2, 50_000, "cash")).await?;
    pick_up(&app, &karyawan, &order, json!({ "payment_method": "qris" }))
        .await
        .assert_redirect();
    let sale = Sale::query().first_or_fail().await?;

    actions::sales::void(&pemilik, &sale, "Salah ambil").await?;

    assert_eq!(Product::find_or_fail(parsel.id).await?.stock, 5);
    app.get("/orders")
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .equals("showing", "menunggu")
        .equals("status", Value::Null)
        .has_count("orders", 1)
        .equals("orders.0.id", order.id)
        .equals("orders.0.picked_up_at", Value::Null);
    app.get("/orders?status=diambil")
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .has_count("orders", 0);
    // The deposit stays in the drawer that took it.
    assert_eq!(open_shift_of(&karyawan).await?.expected_cash().await?, 50_000);
    pick_up(&app, &karyawan, &order, json!({ "payment_method": "qris" }))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn pemilik_cancel_an_order_and_pay_its_deposit_back_from_the_drawer(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().on_shift().create().await?;
    let parsel = create!(Product::factory().paket() { price: 100_000, stock: 5 }).await?;
    let order = take_order(&app, &karyawan, order_of(&parsel, 1, 60_000, "cash")).await?;
    let refund = json!({ "reason": "Tidak jadi", "deposit_outcome": "dikembalikan", "from_drawer": true });

    app.get(format!("/orders/{}", order.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("drawer.cashier", karyawan.name.as_str())
        .equals("drawer.expected_cash", 60_000);
    app.get(format!("/orders/{}", order.id))
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .equals("drawer", json!(null));
    cancel(&app, &karyawan, &order, refund.clone()).await.assert_forbidden();
    cancel(&app, &pemilik, &order, json!({ "reason": "Tidak jadi" }))
        .await
        .assert_invalid(&["deposit_outcome"]);
    cancel(&app, &pemilik, &order, refund.clone())
        .await
        .assert_redirect_to(format!("/orders/{}", order.id));

    let shift = open_shift_of(&karyawan).await?;
    let order = Order::find_or_fail(order.id).await?;
    assert!(order.cancelled_at.is_some());
    assert_eq!(order.deposit_outcome, Some(DepositOutcome::Dikembalikan));
    assert_eq!(order.refund_shift_id, Some(shift.id));
    assert_eq!(shift.expected_cash().await?, 0);
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("drawer.refunded_deposits", 60_000);
    cancel(&app, &pemilik, &order, refund.clone())
        .await
        .assert_invalid(&["order"]);
    pick_up(&app, &karyawan, &order, json!({ "payment_method": "qris" }))
        .await
        .assert_invalid(&["order"]);

    // The drawer is empty now, so a QRIS deposit goes back from outside it.
    let by_qris = take_order(&app, &karyawan, order_of(&parsel, 1, 40_000, "qris")).await?;
    cancel(&app, &pemilik, &by_qris, refund)
        .await
        .assert_invalid(&["from_drawer"]);
    cancel(
        &app,
        &pemilik,
        &by_qris,
        json!({ "reason": "Tidak jadi", "deposit_outcome": "dikembalikan", "from_drawer": false }),
    )
    .await
    .assert_redirect();
    assert_eq!(Order::find_or_fail(by_qris.id).await?.refund_shift_id, None);
    assert_eq!(shift.expected_cash().await?, 0);

    app.get("/orders?status=dibatalkan")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("showing", "dibatalkan")
        .has_count("orders", 2);

    Ok(())
}

#[laravel::test]
async fn a_kept_deposit_is_profit_on_the_day_the_order_was_cancelled(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = create!(Product::factory().paket() { price: 100_000 }).await?;
    let order = take_order(&app, &pemilik, order_of(&parsel, 1, 30_000, "qris")).await?;
    let picked = take_order(&app, &pemilik, order_of(&parsel, 1, 30_000, "qris")).await?;
    actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    pick_up(&app, &pemilik, &picked, json!({ "payment_method": "qris" }))
        .await
        .assert_redirect();

    app.travel_to(store_time(22, 10, 0));
    cancel(
        &app,
        &pemilik,
        &order,
        json!({ "reason": "Tidak datang", "deposit_outcome": "hangus" }),
    )
    .await
    .assert_redirect();
    // Picked up already, it was sold, so there is nothing to cancel.
    cancel(
        &app,
        &pemilik,
        &picked,
        json!({ "reason": "Salah", "deposit_outcome": "hangus" }),
    )
    .await
    .assert_invalid(&["order"]);

    app.get("/reports?period=hari&date=2026-12-22")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.forfeited_deposits", 30_000)
        .equals("total.profit", 30_000);
    app.get("/reports?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.forfeited_deposits", 0);

    Ok(())
}

#[laravel::test]
async fn an_order_without_a_deposit_cancels_without_a_choice(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = create!(Product::factory().paket() { price: 100_000 }).await?;
    let order = take_order(&app, &pemilik, order_of(&parsel, 1, 0, "cash")).await?;

    cancel(&app, &pemilik, &order, json!({ "reason": "Tidak jadi" }))
        .await
        .assert_redirect();

    assert_eq!(Order::find_or_fail(order.id).await?.deposit_outcome, None);

    Ok(())
}

#[laravel::test]
async fn pemilik_see_orders_to_pick_up_today_and_late_ones(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().on_shift().create().await?;
    let parsel = create!(Product::factory().paket() { price: 100_000, stock: 5 }).await?;
    let mut orders = Vec::new();
    for (name, day) in [
        ("Hari ini", 23),
        ("Kemarin", 22),
        ("Besok", 24),
        ("Batal", 23),
        ("Diambil", 23),
    ] {
        let mut input = order_of(&parsel, 1, 0, "cash");
        merge(
            &mut input,
            json!({ "customer_name": name, "pickup_on": format!("2026-12-{day}") }),
        );
        orders.push(take_order(&app, &karyawan, input).await?);
    }
    cancel(&app, &pemilik, &orders[3], json!({ "reason": "Tidak jadi" }))
        .await
        .assert_redirect();
    pick_up(&app, &karyawan, &orders[4], json!({ "payment_method": "qris" }))
        .await
        .assert_redirect();

    app.travel_to(store_time(23, 8, 0));
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("orders_due", 2)
        .equals("orders_due.0.customer_name", "Kemarin")
        .equals("orders_due.1.customer_name", "Hari ini");
    app.get("/reports?period=minggu&date=2026-12-14")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("today", "2026-12-23")
        .has_count("orders_due", 2);
    app.get("/")
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .missing("orders_due");

    Ok(())
}

async fn take_order(app: &Application, cashier: &User, input: Value) -> laravel::Result<Order> {
    let before = Order::query().count().await?;
    let response = app.post("/orders").acting_as(cashier).json(input).await;
    response.assert_redirect();
    let order = Order::query().order_by(Order::id.desc()).first_or_fail().await?;
    assert_eq!(Order::query().count().await?, before + 1);
    response.assert_redirect_to(format!("/orders/{}", order.id));

    Ok(order)
}

async fn pick_up(app: &Application, cashier: &User, order: &Order, input: Value) -> TestResponse {
    app.post(format!("/orders/{}/pickups", order.id))
        .acting_as(cashier)
        .json(input)
        .await
}

async fn cancel(app: &Application, user: &User, order: &Order, input: Value) -> TestResponse {
    app.post(format!("/orders/{}/cancellations", order.id))
        .acting_as(user)
        .json(input)
        .await
}

/// Without a deposit, there is no method to pay it.
fn order_of(product: &Product, quantity: u32, deposit: u32, method: &str) -> Value {
    let mut input = json!({
        "customer_name": "Pak Darto",
        "pickup_on": "2026-12-23",
        "items": [{ "product_id": product.id, "quantity": quantity }],
        "deposit": deposit,
    });
    if deposit > 0 {
        input["deposit_method"] = json!(method);
    }

    input
}

fn merge(input: &mut Value, changes: Value) {
    for (key, value) in changes.as_object().expect("changes should be an object") {
        input[key] = value.clone();
    }
}

async fn open_shift_of(user: &User) -> laravel::Result<Shift> {
    Ok(Shift::open_for(user)
        .await?
        .expect("the user should have an open shift"))
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
