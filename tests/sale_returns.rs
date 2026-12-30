use app::actions;
use app::models::{
    CashOutKind, Customer, MovementKind, PaymentMethod, Product, STORE_TIMEZONE, Sale, SaleItem, SaleReturn,
    SaleReturnItem, Settings, Shift, ShiftKind, StockMovement, User,
};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

#[laravel::test]
async fn a_return_recounts_what_is_left_with_its_tax_and_rounding(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let mut settings = Settings::current().await?;
    update!(settings { tax_percent: 11_u32 }).await?;
    let jeruk = jeruk().await?;
    let parsel = parsel().await?;
    let mut order = qris(&[(&jeruk, 1_250), (&parsel, 1)]);
    order["items"][0]["discount"] = json!(2_375);
    // Rp122.000 of fruit, Rp13.420 tax, and Rp135.420 rounds to Rp135.500...
    let sale = sell(&app, &pemilik, order).await?;
    let items = items_of(&sale).await?;
    // A later tax leaves the receipt's own alone...
    update!(settings { tax_percent: 12_u32 }).await?;

    // 1 kg is left at Rp19.500, less 4/5 of the discount, so Rp17.600. With the parsel that's Rp117.600,
    // plus Rp12.936 tax, and Rp130.536 rounds to Rp130.500...
    let first = give_back(&app, &pemilik, &sale, &[(&items[0], 250, false)], "Kurang manis").await?;
    assert_eq!(
        (first.refund, first.tax, first.user_id, first.shift_id),
        (5_000, 484, pemilik.id, None)
    );
    assert_eq!(first.reason, "Kurang manis");
    assert_eq!(returned_items(&first).await?, [(items[0].id, 250, 4_400, 3_750, false)]);

    let rest = give_back(
        &app,
        &pemilik,
        &sale,
        &[(&items[0], 1_000, false), (&items[1], 1, false)],
        "Batal beli",
    )
    .await?;
    assert_eq!((rest.refund, rest.tax), (130_500, 12_936));
    assert_eq!(
        returned_items(&rest).await?,
        [
            (items[0].id, 1_000, 17_600, 15_000, false),
            (items[1].id, 1, 100_000, 50_000, false)
        ]
    );

    returning(&app, &pemilik, &sale, &[(&items[0], 1, false)], "Lagi")
        .await
        .assert_invalid(&["items.0.quantity"]);
    app.get(format!("/sales/{}", sale.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("can_return", false)
        .has_count("returns", 2)
        .equals("returns.0.refund", 5_000)
        .equals("returns.0.items.0.product_name", jeruk.name.as_str())
        .equals("returns.0.items.0.quantity", 250)
        .equals("returns.0.items.0.subtotal", 4_400)
        .missing("returns.0.items.0.cost");
    app.get(format!("/sales/{}/sale-returns/create", sale.id))
        .acting_as(&pemilik)
        .await
        .assert_redirect_to(format!("/sales/{}", sale.id));
    // Everything came back the same day, so the day sold nothing and owes no tax...
    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 0)
        .equals("total.returns", 135_500)
        .equals("total.tax", 0)
        .equals("total.cost", 0)
        .equals("total.profit", 0);

    Ok(())
}

#[laravel::test]
async fn returned_fruit_goes_back_to_stock_or_is_thrown_away(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let parsel = parsel().await?;
    let sale = sell(&app, &kasir, qris(&[(&jeruk, 2_000), (&parsel, 2)])).await?;
    let items = items_of(&sale).await?;
    let before = StockMovement::query()
        .latest(StockMovement::id)
        .first_or_fail()
        .await?
        .id;

    give_back(
        &app,
        &kasir,
        &sale,
        &[(&items[0], 500, false), (&items[1], 1, true)],
        "Busuk di dalam",
    )
    .await?;

    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 8_500);
    assert_eq!(Product::find_or_fail(parsel.id).await?.stock, 8);
    let movements = StockMovement::query()
        .filter(StockMovement::id.gt(before))
        .order_by(StockMovement::id)
        .get()
        .await?;
    let changes: Vec<(u64, MovementKind, i64, i64, Option<u64>)> = movements
        .iter()
        .map(|movement| {
            (
                movement.product_id,
                movement.kind,
                movement.quantity,
                movement.cost,
                movement.sale_id,
            )
        })
        .collect();
    assert_eq!(
        changes,
        [
            (jeruk.id, MovementKind::Retur, 500, 7_500, Some(sale.id)),
            (parsel.id, MovementKind::Retur, 1, 50_000, Some(sale.id)),
            (parsel.id, MovementKind::Terbuang, -1, -50_000, None),
        ]
    );
    assert!(movements.iter().all(|movement| movement.user_id == kasir.id));
    assert_eq!(movements[0].note.as_deref(), Some("Busuk di dalam"));
    assert_eq!(
        movements[2].note.as_deref(),
        Some(format!("Retur {}: Busuk di dalam", sale.number).as_str())
    );

    Ok(())
}

#[laravel::test]
async fn karyawan_take_back_only_sales_of_their_open_shift(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = parsel().await?;
    let sale = sell(&app, &kasir, qris(&[(&parsel, 2)])).await?;
    let items = items_of(&sale).await?;
    let form = format!("/sales/{}/sale-returns/create", sale.id);

    app.get(&form)
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("Sales/Returns/Create")
        .equals("sale.id", sale.id)
        .equals("items.0.id", items[0].id)
        .equals("items.0.left", 2)
        .equals("remaining_total", 200_000)
        .missing("items.0.cost");

    let other = User::factory().on_shift().create().await?;
    app.get(&form).acting_as(&other).await.assert_forbidden();
    returning(&app, &other, &sale, &[(&items[0], 1, false)], "Rusak")
        .await
        .assert_forbidden();

    let mut shift = Shift::find_or_fail(sale.shift_id).await?;
    actions::shifts::close(&mut shift, None).await?;
    create!(Shift {
        uuid: str::uuid(),
        user_id: kasir.id,
        kind: ShiftKind::Shift2,
        opening_cash: 0,
        opened_at: laravel::now(),
    })
    .await?;
    app.get(format!("/sales/{}", sale.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_return", false);
    returning(&app, &kasir, &sale, &[(&items[0], 1, false)], "Rusak")
        .await
        .assert_forbidden();

    let pemilik = User::factory().pemilik().create().await?;
    give_back(&app, &pemilik, &sale, &[(&items[0], 1, false)], "Rusak").await?;

    Ok(())
}

#[laravel::test]
async fn karyawan_pay_cash_back_from_their_own_drawer(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = parsel().await?;
    let sale = sell(&app, &kasir, cash(&[(&parsel, 2)], 200_000)).await?;
    let items = items_of(&sale).await?;
    let shift = Shift::find_or_fail(sale.shift_id).await?;
    actions::cash_outs::record(&kasir, &shift, CashOutKind::DiambilPemilik, 150_000, "Setor bank").await?;

    // Pemilik took most of it, so Rp50.000 is left in the drawer...
    returning(&app, &kasir, &sale, &[(&items[0], 1, false)], "Rusak")
        .await
        .assert_invalid(&["refund"]);

    let mut shift = Shift::find_or_fail(sale.shift_id).await?;
    update!(shift {
        opening_cash: 50_000_u32
    })
    .await?;
    let given = give_back(&app, &kasir, &sale, &[(&items[0], 1, false)], "Rusak").await?;
    assert_eq!(given.shift_id, Some(shift.id));
    assert_eq!(shift.expected_cash().await?, 0);
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("drawer.refunded_returns", 100_000);

    Ok(())
}

#[laravel::test]
async fn pemilik_pay_cash_back_from_the_running_drawer_or_from_outside(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let parsel = parsel().await?;
    let sale = sell(&app, &kasir, cash(&[(&parsel, 3)], 300_000)).await?;
    let items = items_of(&sale).await?;
    let shift = Shift::find_or_fail(sale.shift_id).await?;
    let one = [(&items[0], 1, false)];

    app.get(format!("/sales/{}/sale-returns/create", sale.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("drawer.expected_cash", 300_000)
        .equals("asks_drawer", true);
    returning(&app, &pemilik, &sale, &one, "Rusak")
        .await
        .assert_invalid(&["from_drawer"]);

    let outside = give_back_from(&app, &pemilik, &sale, &one, false).await?;
    assert_eq!(outside.shift_id, None);
    assert_eq!(shift.expected_cash().await?, 300_000);

    let drawer = give_back_from(&app, &pemilik, &sale, &one, true).await?;
    assert_eq!(drawer.shift_id, Some(shift.id));
    assert_eq!(shift.expected_cash().await?, 200_000);

    // Karyawan never choose: the money leaves their own drawer.
    app.get(format!("/sales/{}/sale-returns/create", sale.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("drawer", Value::Null)
        .equals("asks_drawer", false);
    let own = give_back_from(&app, &kasir, &sale, &one, false).await?;
    assert_eq!(own.shift_id, Some(shift.id));
    // The cashier's own report counts only the return they made...
    app.get("/reports")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("payments.cash", 200_000)
        .equals("payments.refunds", 100_000);

    Ok(())
}

#[laravel::test]
async fn a_split_payment_is_paid_back_in_cash(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let parsel = parsel().await?;
    let mut split = qris(&[(&parsel, 3)]);
    split["cash_part"] = json!(150_000);
    let sale = sell(&app, &kasir, split).await?;
    let items = items_of(&sale).await?;
    let shift = Shift::find_or_fail(sale.shift_id).await?;
    let one = [(&items[0], 1, false)];

    app.get(format!("/sales/{}/sale-returns/create", sale.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("drawer.expected_cash", 150_000)
        .equals("asks_drawer", true);
    let outside = give_back_from(&app, &pemilik, &sale, &one, false).await?;
    assert_eq!(outside.shift_id, None);

    // Rp200.000 back is more than the Rp150.000 paid in cash, and it all goes back in cash.
    let own = give_back(&app, &kasir, &sale, &one, "Rusak").await?;
    assert_eq!(own.shift_id, Some(shift.id));
    assert_eq!(shift.expected_cash().await?, 150_000 - 100_000);

    Ok(())
}

#[laravel::test]
async fn returned_bon_comes_off_what_the_customer_owes(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let customer = Customer::factory().create().await?;
    let parsel = parsel().await?;
    let mut order = qris(&[(&parsel, 2)]);
    order["payment_method"] = json!("bon");
    order["customer_id"] = json!(customer.id);
    let sale = sell(&app, &pemilik, order).await?;
    let items = items_of(&sale).await?;

    give_back(&app, &pemilik, &sale, &[(&items[0], 1, false)], "Rusak").await?;

    assert_eq!(customer.debt().await?, 100_000);
    let unpaid = customer.unpaid_bon().await?;
    assert_eq!(unpaid.len(), 1);
    assert_eq!((unpaid[0].id, unpaid[0].remaining), (sale.id, 100_000));

    let shift = Shift::open_for(&pemilik).await?;
    actions::debt_payments::record(&pemilik, shift.as_ref(), &customer, 100_000, PaymentMethod::Qris).await?;
    // Paid off, so there is no debt left to take it off...
    returning(&app, &pemilik, &sale, &[(&items[0], 1, false)], "Rusak")
        .await
        .assert_invalid(&["refund"]);
    assert_eq!(customer.debt().await?, 0);
    // No money went back, so the bon sold today is what came off...
    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("payments.bon", 100_000)
        .equals("payments.refunds", 0);

    Ok(())
}

#[laravel::test]
async fn voided_and_picked_up_sales_are_not_returned_and_returned_ones_are_not_voided(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let kasir = User::factory().on_shift().create().await?;
    let parsel = parsel().await?;

    let voided = sell(&app, &kasir, qris(&[(&parsel, 1)])).await?;
    actions::sales::void(&kasir, &voided, "Salah buah").await?;
    returning(
        &app,
        &kasir,
        &voided,
        &[(&items_of(&voided).await?[0], 1, false)],
        "Rusak",
    )
    .await
    .assert_invalid(&["items"]);
    app.get(format!("/sales/{}", voided.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_return", false);

    app.post("/orders")
        .acting_as(&kasir)
        .json(json!({
            "customer_name": "Pak Darto",
            "pickup_on": "2026-12-23",
            "items": [{ "product_id": parsel.id, "quantity": 1 }],
            "deposit": 0,
        }))
        .await
        .assert_redirect();
    let order = app::models::Order::query().first_or_fail().await?;
    app.post(format!("/orders/{}/pickups", order.id))
        .acting_as(&kasir)
        .json(json!({ "payment_method": "qris" }))
        .await
        .assert_redirect();
    let pickup = Sale::query().latest(Sale::id).first_or_fail().await?;
    returning(
        &app,
        &kasir,
        &pickup,
        &[(&items_of(&pickup).await?[0], 1, false)],
        "Rusak",
    )
    .await
    .assert_invalid(&["items"]);
    app.get(format!("/sales/{}", pickup.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_return", false);

    let sale = sell(&app, &kasir, qris(&[(&parsel, 2)])).await?;
    give_back(&app, &kasir, &sale, &[(&items_of(&sale).await?[0], 1, false)], "Rusak").await?;
    app.get(format!("/sales/{}", sale.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_void", false)
        .equals("can_return", true);
    app.get(format!("/sales/{}/voids/create", sale.id))
        .acting_as(&kasir)
        .await
        .assert_redirect_to(format!("/sales/{}", sale.id));
    app.post(format!("/sales/{}/voids", sale.id))
        .acting_as(&kasir)
        .json(json!({ "reason": "Salah buah" }))
        .await
        .assert_invalid(&["reason"]);
    assert!(Sale::find_or_fail(sale.id).await?.voided_at.is_none());

    Ok(())
}

#[laravel::test]
async fn a_return_needs_a_reason_and_fruit_left_on_the_receipt(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = parsel().await?;
    let sale = sell(&app, &kasir, qris(&[(&parsel, 2)])).await?;
    let other = sell(&app, &kasir, qris(&[(&parsel, 1)])).await?;
    let item = &items_of(&sale).await?[0];

    returning(&app, &kasir, &sale, &[(item, 1, false)], "  ")
        .await
        .assert_invalid(&["reason"]);
    returning(&app, &kasir, &sale, &[(item, 0, false)], "Rusak")
        .await
        .assert_invalid(&["items"]);
    returning(&app, &kasir, &sale, &[(&items_of(&other).await?[0], 1, false)], "Rusak")
        .await
        .assert_invalid(&["items.0.sale_item_id"]);
    returning(&app, &kasir, &sale, &[(item, 3, false)], "Rusak")
        .await
        .assert_invalid(&["items.0.quantity"]);
    // The same line twice can't take back more than it holds...
    returning(&app, &kasir, &sale, &[(item, 2, false), (item, 1, false)], "Rusak")
        .await
        .assert_invalid(&["items.1.quantity"]);

    assert_eq!(SaleReturn::query().count().await?, 0);
    assert_eq!(Product::find_or_fail(parsel.id).await?.stock, 7);

    Ok(())
}

#[laravel::test]
async fn the_return_slip_prints_once_for_whoever_may_see_the_receipt(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = parsel().await?;
    let sale = sell(&app, &kasir, qris(&[(&parsel, 3)])).await?;
    let item = &items_of(&sale).await?[0];

    app.post(format!("/sales/{}/sale-returns", sale.id))
        .acting_as(&kasir)
        .json(return_of(&[(item, 1, false)], "Rusak"))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Sales/Returns/Show")
        .flash("print", json!(true));
    let first = SaleReturn::query().latest(SaleReturn::id).first_or_fail().await?;
    give_back(&app, &kasir, &sale, &[(item, 1, true)], "Memar").await?;

    app.get(format!("/sale-returns/{}", first.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("Sales/Returns/Show")
        .equals("sale.id", sale.id)
        .equals("sale_return.refund", 100_000)
        .equals("sale_return.reason", "Rusak")
        .equals("recorded_by", kasir.name.as_str())
        .equals("remaining_total", 200_000)
        .equals("items.0.quantity", 1)
        .equals("items.0.product_name", parsel.name.as_str())
        .missing("items.0.cost");

    let other = User::factory().on_shift().create().await?;
    app.get(format!("/sale-returns/{}", first.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn returns_count_on_the_day_they_are_made(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    let jeruk = jeruk().await?;
    let parsel = parsel().await?;
    // Rp24.375 rounds to Rp24.500, and 1,25 kg cost Rp18.750...
    let cash_sale = sell(&app, &kasir, cash(&[(&jeruk, 1_250)], 50_000)).await?;
    let qris_sale = sell(&app, &kasir, qris(&[(&parsel, 2)])).await?;

    app.travel_to(store_time(22, 10, 0));
    // 1 kg is left at Rp19.500, so Rp5.000 comes back, and Rp4.875 of it was the jeruk's...
    give_back_from(
        &app,
        &pemilik,
        &cash_sale,
        &[(&items_of(&cash_sale).await?[0], 250, true)],
        false,
    )
    .await?;
    give_back(
        &app,
        &pemilik,
        &qris_sale,
        &[(&items_of(&qris_sale).await?[0], 1, false)],
        "Rusak",
    )
    .await?;

    app.get("/reports?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 224_500)
        .equals("total.returns", 0);
    app.get("/reports?period=hari&date=2026-12-22")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.transactions", 0)
        .equals("total.sales", -105_000)
        .equals("total.returns", 105_000)
        .equals("total.cost", -(3_750 + 50_000))
        .equals("total.discarded", 3_750)
        .equals("total.profit", -105_000 + 53_750 - 3_750)
        .equals(
            "payments",
            json!({ "cash": -5_000, "qris": -100_000, "transfer": 0, "bon": 0, "bon_paid": 0, "deposits": 0, "deposits_used": 0, "refunds": 105_000 }),
        )
        .equals("product_earnings.0.product_id", jeruk.id)
        .equals("product_earnings.0.sold", -250)
        .equals("product_earnings.0.sales", -4_875)
        .equals("product_earnings.0.cost", -3_750)
        .equals("product_earnings.0.discarded_quantity", 250)
        .equals("product_earnings.0.profit", -4_875)
        .equals("product_earnings.1.product_id", parsel.id)
        .equals("product_earnings.1.sold", -1)
        .equals("product_earnings.1.sales", -100_000)
        .equals("product_earnings.1.cost", -50_000)
        .equals("product_earnings.1.profit", -50_000);

    Ok(())
}

async fn returning(
    app: &Application,
    user: &User,
    sale: &Sale,
    lines: &[(&SaleItem, u32, bool)],
    reason: &str,
) -> TestResponse {
    app.post(format!("/sales/{}/sale-returns", sale.id))
        .acting_as(user)
        .json(return_of(lines, reason))
        .await
}

/// Returns `lines` and checks the return was saved.
async fn give_back(
    app: &Application,
    user: &User,
    sale: &Sale,
    lines: &[(&SaleItem, u32, bool)],
    reason: &str,
) -> laravel::Result<SaleReturn> {
    let response = returning(app, user, sale, lines, reason).await;

    saved_return(response).await
}

/// Returns `lines` of a cash sale, with the money from the drawer or from outside it.
async fn give_back_from(
    app: &Application,
    user: &User,
    sale: &Sale,
    lines: &[(&SaleItem, u32, bool)],
    from_drawer: bool,
) -> laravel::Result<SaleReturn> {
    let mut input = return_of(lines, "Rusak");
    input["from_drawer"] = json!(from_drawer);
    let response = app
        .post(format!("/sales/{}/sale-returns", sale.id))
        .acting_as(user)
        .json(input)
        .await;

    saved_return(response).await
}

async fn saved_return(response: TestResponse) -> laravel::Result<SaleReturn> {
    let saved = SaleReturn::query().latest(SaleReturn::id).first_or_fail().await?;
    response.assert_redirect_to(format!("/sale-returns/{}", saved.id));

    Ok(saved)
}

fn return_of(lines: &[(&SaleItem, u32, bool)], reason: &str) -> Value {
    let items: Vec<Value> = lines
        .iter()
        .map(|(item, quantity, discarded)| {
            json!({ "sale_item_id": item.id, "quantity": quantity, "discarded": discarded })
        })
        .collect();

    json!({ "reason": reason, "items": items })
}

async fn returned_items(sale_return: &SaleReturn) -> laravel::Result<Vec<(u64, u32, u32, i64, bool)>> {
    let items = SaleReturnItem::query()
        .filter(SaleReturnItem::sale_return_id.eq(sale_return.id))
        .order_by(SaleReturnItem::id)
        .get()
        .await?;

    Ok(items
        .iter()
        .map(|item| {
            (
                item.sale_item_id,
                item.quantity,
                item.subtotal,
                item.cost,
                item.discarded,
            )
        })
        .collect())
}

async fn sell(app: &Application, cashier: &User, sale: Value) -> laravel::Result<Sale> {
    let response = app.post("/sales").acting_as(cashier).json(sale).await;
    let sale = Sale::query().latest(Sale::id).first_or_fail().await?;

    response.assert_redirect_to(format!("/sales/{}", sale.id));

    Ok(sale)
}

async fn items_of(sale: &Sale) -> laravel::Result<Vec<SaleItem>> {
    SaleItem::query()
        .filter(SaleItem::sale_id.eq(sale.id))
        .order_by(SaleItem::id)
        .get()
        .await
}

fn qris(lines: &[(&Product, u32)]) -> Value {
    let items: Vec<Value> = lines
        .iter()
        .map(|(product, quantity)| json!({ "product_id": product.id, "quantity": quantity }))
        .collect();

    json!({ "uuid": str::uuid(), "payment_method": "qris", "items": items })
}

fn cash(lines: &[(&Product, u32)], paid_amount: u32) -> Value {
    let mut sale = qris(lines);
    sale["payment_method"] = json!("cash");
    sale["paid_amount"] = json!(paid_amount);

    sale
}

/// Rp19.500 a kg, bought at Rp15.000.
async fn jeruk() -> laravel::Result<Product> {
    create!(Product::factory() {
        price: 19_500_u32,
        stock: 10_000,
        avg_cost: 15_000_u32,
    })
    .await
}

/// Rp100.000 a paket, made for Rp50.000.
async fn parsel() -> laravel::Result<Product> {
    create!(Product::factory().paket() {
        price: 100_000_u32,
        stock: 10,
        avg_cost: 50_000_u32,
    })
    .await
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
