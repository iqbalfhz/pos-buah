use app::actions;
use app::actions::orders::NewOrder;
use app::actions::sales::{Payment, SaleLine};
use app::models::{
    Customer, PaymentCheck, PaymentKind, PaymentMethod, Product, STORE_TIMEZONE, Sale, Settings, Shift, ShiftKind, User,
};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

const PAGE: &str = "/payment-checks?date=2026-12-21";

#[laravel::test]
async fn pemilik_tick_off_qris_and_transfer_that_reached_the_account(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = User::factory().create().await?;
    let ani = create!(Customer::factory() { name: "Bu Ani", debt_limit: Some(500_000_u32) }).await?;
    let jeruk = create!(Product::factory() { price: 20_000_u32, stock: 50_000 }).await?;
    let parsel = create!(Product::factory().paket() { price: 75_000_u32, stock: 10 }).await?;
    app.travel_to(store_time(21, 7, 0));
    let order =
        actions::orders::record(&pemilik, None, &parsel_order(&parsel, 25_000, PaymentMethod::Transfer)).await?;
    app.travel_to(store_time(21, 7, 30));
    let paid_ahead =
        actions::orders::record(&pemilik, None, &parsel_order(&parsel, 75_000, PaymentMethod::Qris)).await?;

    app.travel_to(store_time(21, 8, 0));
    let shift = actions::shifts::open(&rina, ShiftKind::Shift1, 100_000).await?;
    let qris = sell(&rina, &shift, PaymentMethod::Qris, &parsel, 1, None).await?;
    actions::orders::record(&rina, Some(&shift), &parsel_order(&parsel, 10_000, PaymentMethod::Cash)).await?;
    let cash = sell(&rina, &shift, PaymentMethod::Cash, &jeruk, 1_000, None).await?;
    let bon = sell(&rina, &shift, PaymentMethod::Bon, &jeruk, 1_000, Some(&ani)).await?;
    let mistake = sell(&rina, &shift, PaymentMethod::Transfer, &jeruk, 1_000, None).await?;
    actions::sales::void(&rina, &mistake, "Salah barang").await?;
    app.travel_to(store_time(21, 9, 0));
    // Only what is left after the deposit comes in now, and nothing for an order its DP paid in full.
    let pickup = actions::orders::pick_up(&rina, Some(&shift), &order, Some(PaymentMethod::Qris), None).await?;
    let paid_pickup = actions::orders::pick_up(&rina, Some(&shift), &paid_ahead, None, None).await?;
    app.travel_to(store_time(21, 9, 30));
    let bon_paid = actions::debt_payments::record(&rina, Some(&shift), &ani, 10_000, PaymentMethod::Transfer).await?;
    let typo = actions::debt_payments::record(&rina, Some(&shift), &ani, 5_000, PaymentMethod::Qris).await?;
    actions::debt_payments::cancel(&pemilik, &typo, "Salah ketik").await?;
    let cash_paid = actions::debt_payments::record(&rina, Some(&shift), &ani, 5_000, PaymentMethod::Cash).await?;
    // Paid the day after, so it waits on that day.
    app.travel_to(store_time(22, 8, 0));
    sell(&rina, &shift, PaymentMethod::Qris, &jeruk, 1_000, None).await?;

    app.get(PAGE)
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("PaymentChecks/Index")
        .equals("date", "2026-12-21")
        .has_count("payments", 5)
        .equals("payments.0.kind", "deposit")
        .equals("payments.0.id", order.id)
        .equals("payments.0.paid_at", store_time(21, 7, 0).timestamp())
        .equals("payments.0.method", "transfer")
        .equals("payments.0.amount", 25_000)
        .equals("payments.0.description", "DP pesanan Pak Darto")
        .equals("payments.0.href", format!("/orders/{}", order.id))
        .equals("payments.1.id", paid_ahead.id)
        .equals("payments.1.method", "qris")
        .equals("payments.1.amount", 75_000)
        .equals("payments.2.kind", "sale")
        .equals("payments.2.id", qris.id)
        .equals("payments.2.method", "qris")
        .equals("payments.2.amount", 75_000)
        .equals("payments.2.description", format!("Struk {}", qris.number))
        .equals("payments.2.href", format!("/sales/{}", qris.id))
        .equals("payments.3.id", pickup.id)
        .equals("payments.3.amount", 50_000)
        .equals("payments.4.kind", "debt_payment")
        .equals("payments.4.id", bon_paid.id)
        .equals("payments.4.method", "transfer")
        .equals("payments.4.amount", 10_000)
        .equals("payments.4.description", "Bayar bon Bu Ani")
        .equals("payments.4.href", format!("/debt-payments/{}", bon_paid.id))
        .equals("payments.2.check", Value::Null)
        .equals("payments.2.is_before_checks", false);

    check(&app, &pemilik, json!({})).await.assert_invalid(&["kind", "id"]);
    for (kind, id) in [
        (PaymentKind::Sale, cash.id),
        (PaymentKind::Sale, bon.id),
        (PaymentKind::Sale, mistake.id),
        (PaymentKind::Sale, paid_pickup.id),
        (PaymentKind::DebtPayment, typo.id),
        (PaymentKind::DebtPayment, cash_paid.id),
    ] {
        check(&app, &pemilik, json!({ "kind": kind, "id": id }))
            .await
            .assert_invalid(&["id"]);
    }
    check(&app, &pemilik, sale(&qris)).await.assert_redirect();
    check(&app, &pemilik, sale(&qris)).await.assert_invalid(&["id"]);
    check(&app, &pemilik, json!({ "kind": "deposit", "id": order.id }))
        .await
        .assert_redirect();
    check(&app, &pemilik, json!({ "kind": "debt_payment", "id": bon_paid.id }))
        .await
        .assert_redirect();
    app.get(PAGE)
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("payments.0.check.checked_by", "Iqbal")
        .equals("payments.0.check.checked_at", store_time(22, 8, 0).timestamp())
        .equals("payments.1.check", Value::Null)
        .equals("payments.2.check.checked_by", "Iqbal")
        .equals("payments.3.check", Value::Null)
        .equals("payments.4.check.checked_by", "Iqbal");

    // A tick made by mistake comes off, and the payment may be ticked again later.
    let mark = PaymentCheck::query()
        .filter(PaymentCheck::sale_id.eq(qris.id))
        .first_or_fail()
        .await?;
    assert_eq!(mark.checked_by, pemilik.id);
    uncheck(&app, &pemilik, &mark).await.assert_redirect();
    uncheck(&app, &pemilik, &mark).await.assert_invalid(&["payment_check"]);
    let taken_back = PaymentCheck::find_or_fail(mark.id).await?;
    assert_eq!(taken_back.unchecked_at, Some(store_time(22, 8, 0).timestamp()));
    assert_eq!(taken_back.unchecked_by, Some(pemilik.id));
    app.get(PAGE)
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("payments.0.check.checked_by", "Iqbal")
        .equals("payments.2.check", Value::Null);
    check(&app, &pemilik, sale(&qris)).await.assert_redirect();
    assert_eq!(PaymentCheck::query().count().await?, 4);
    app.get(PAGE)
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("payments.2.check.checked_by", "Iqbal");

    Ok(())
}

#[laravel::test]
async fn unchecked_payments_wait_in_perlu_dicek_from_two_days_on(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = User::factory().create().await?;
    let ani = create!(Customer::factory() { debt_limit: Some(500_000_u32) }).await?;
    let jeruk = create!(Product::factory() { price: 20_000_u32, stock: 50_000 }).await?;
    let parsel = create!(Product::factory().paket() { price: 75_000_u32, stock: 10 }).await?;
    app.travel_to(store_time(21, 8, 0));
    let shift = actions::shifts::open(&rina, ShiftKind::Shift1, 100_000).await?;
    let qris = sell(&rina, &shift, PaymentMethod::Qris, &jeruk, 2_000, None).await?;
    let transfer = sell(&rina, &shift, PaymentMethod::Transfer, &jeruk, 1_000, None).await?;
    sell(&rina, &shift, PaymentMethod::Bon, &jeruk, 1_000, Some(&ani)).await?;
    let order =
        actions::orders::record(&rina, Some(&shift), &parsel_order(&parsel, 25_000, PaymentMethod::Qris)).await?;
    let bon_paid = actions::debt_payments::record(&rina, Some(&shift), &ani, 10_000, PaymentMethod::Transfer).await?;
    app.travel_to(store_time(22, 8, 0));
    sell(&rina, &shift, PaymentMethod::Qris, &jeruk, 1_000, None).await?;

    app.travel_to(store_time(22, 21, 0));
    assert_waiting(&app, &pemilik, "/", json!([])).await;

    app.travel_to(store_time(23, 8, 0));
    let waiting = json!([{ "date": "2026-12-21", "count": 4, "amount": 95_000 }]);
    assert_waiting(&app, &pemilik, "/", waiting.clone()).await;
    assert_waiting(&app, &pemilik, "/reports", waiting).await;

    check(&app, &pemilik, sale(&qris)).await.assert_redirect();
    check(&app, &pemilik, json!({ "kind": "deposit", "id": order.id }))
        .await
        .assert_redirect();
    check(&app, &pemilik, json!({ "kind": "debt_payment", "id": bon_paid.id }))
        .await
        .assert_redirect();
    let only_transfer = json!([{ "date": "2026-12-21", "count": 1, "amount": 20_000 }]);
    assert_waiting(&app, &pemilik, "/", only_transfer.clone()).await;

    check(&app, &pemilik, sale(&transfer)).await.assert_redirect();
    assert_waiting(&app, &pemilik, "/", json!([])).await;

    // A tick taken back waits again.
    let mark = PaymentCheck::query()
        .filter(PaymentCheck::sale_id.eq(transfer.id))
        .first_or_fail()
        .await?;
    uncheck(&app, &pemilik, &mark).await.assert_redirect();
    assert_waiting(&app, &pemilik, "/", only_transfer).await;

    Ok(())
}

#[laravel::test]
async fn payments_from_before_checking_began_are_not_asked_about(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = User::factory().create().await?;
    let jeruk = create!(Product::factory() { price: 20_000_u32, stock: 50_000 }).await?;
    app.travel_to(store_time(21, 8, 0));
    let shift = actions::shifts::open(&rina, ShiftKind::Shift1, 100_000).await?;
    sell(&rina, &shift, PaymentMethod::Qris, &jeruk, 2_000, None).await?;
    let mut settings = Settings::current().await?;
    update!(settings {
        payment_checks_from: store_time(21, 12, 0).timestamp()
    })
    .await?;
    app.travel_to(store_time(21, 12, 0));
    sell(&rina, &shift, PaymentMethod::Qris, &jeruk, 1_000, None).await?;

    app.travel_to(store_time(23, 8, 0));
    assert_waiting(
        &app,
        &pemilik,
        "/",
        json!([{ "date": "2026-12-21", "count": 1, "amount": 20_000 }]),
    )
    .await;
    app.get(PAGE)
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("payments.0.is_before_checks", true)
        .equals("payments.1.is_before_checks", false);

    Ok(())
}

#[laravel::test]
async fn only_the_qris_or_transfer_part_of_a_split_payment_is_checked(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = User::factory().create().await?;
    let parsel = create!(Product::factory().paket() { price: 75_000_u32, stock: 10 }).await?;
    app.travel_to(store_time(21, 8, 0));
    let shift = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    let line = SaleLine {
        product_id: parsel.id,
        quantity: 1,
        discount: 0,
    };
    let split = Payment {
        method: PaymentMethod::Transfer,
        paid_amount: None,
        cash_part: Some(50_000),
        customer_id: None,
    };
    let sale = actions::sales::record(&rina, &shift, str::uuid(), &[line], 0, &split).await?;

    app.get(PAGE)
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("payments", 1)
        .equals("payments.0.id", sale.id)
        .equals("payments.0.amount", 25_000);
    app.travel_to(store_time(23, 8, 0));
    assert_waiting(
        &app,
        &pemilik,
        "/",
        json!([{ "date": "2026-12-21", "count": 1, "amount": 25_000 }]),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_page_shows_today_without_a_date_or_for_a_day_to_come(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    app.travel_to(store_time(23, 8, 0));

    for url in ["/payment-checks", "/payment-checks?date=2026-12-24"] {
        app.get(url)
            .acting_as(&pemilik)
            .await
            .assert_inertia()
            .equals("date", "2026-12-23")
            .equals("payments", json!([]));
    }

    Ok(())
}

#[laravel::test]
async fn only_pemilik_check_payments(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = User::factory().create().await?;
    let jeruk = create!(Product::factory() { price: 20_000_u32, stock: 50_000 }).await?;
    app.travel_to(store_time(21, 8, 0));
    let shift = actions::shifts::open(&rina, ShiftKind::Shift1, 100_000).await?;
    let qris = sell(&rina, &shift, PaymentMethod::Qris, &jeruk, 1_000, None).await?;
    let transfer = sell(&rina, &shift, PaymentMethod::Transfer, &jeruk, 1_000, None).await?;
    check(&app, &pemilik, sale(&qris)).await.assert_redirect();
    let mark = PaymentCheck::query().first_or_fail().await?;

    app.get(PAGE).acting_as(&rina).await.assert_forbidden();
    check(&app, &rina, sale(&transfer)).await.assert_forbidden();
    uncheck(&app, &rina, &mark).await.assert_forbidden();
    assert_eq!(PaymentCheck::query().count().await?, 1);
    assert_eq!(PaymentCheck::find_or_fail(mark.id).await?.unchecked_at, None);
    for url in ["/", "/reports"] {
        app.get(url)
            .acting_as(&rina)
            .await
            .assert_inertia()
            .missing("unchecked_payments");
    }

    Ok(())
}

async fn check(app: &Application, user: &User, payment: Value) -> TestResponse {
    app.post("/payment-checks").acting_as(user).json(payment).await
}

async fn uncheck(app: &Application, user: &User, mark: &PaymentCheck) -> TestResponse {
    app.delete(format!("/payment-checks/{}", mark.id)).acting_as(user).await
}

fn sale(sale: &Sale) -> Value {
    json!({ "kind": "sale", "id": sale.id })
}

async fn assert_waiting(app: &Application, pemilik: &User, url: &str, waiting: Value) {
    app.get(url)
        .acting_as(pemilik)
        .await
        .assert_inertia()
        .equals("unchecked_payments", waiting);
}

/// One Rp75.000 parsel for Pak Darto, with `deposit` of it paid ahead.
fn parsel_order(parsel: &Product, deposit: u32, deposit_method: PaymentMethod) -> NewOrder {
    NewOrder {
        customer_name: "Pak Darto".to_owned(),
        phone: None,
        pickup_on: store_time(21, 8, 0).date(),
        note: None,
        lines: vec![SaleLine {
            product_id: parsel.id,
            quantity: 1,
            discount: 0,
        }],
        deposit,
        deposit_method: Some(deposit_method),
        delivery: None,
    }
}

async fn sell(
    cashier: &User,
    shift: &Shift,
    payment_method: PaymentMethod,
    product: &Product,
    quantity: u32,
    customer: Option<&Customer>,
) -> laravel::Result<Sale> {
    const PLENTY_OF_CASH: u32 = 1_000_000;
    let line = SaleLine {
        product_id: product.id,
        quantity,
        discount: 0,
    };
    let paid_amount = (payment_method != PaymentMethod::Bon).then_some(PLENTY_OF_CASH);

    actions::sales::record(
        cashier,
        shift,
        str::uuid(),
        &[line],
        0,
        &Payment {
            method: payment_method,
            paid_amount,
            cash_part: None,
            customer_id: customer.map(|customer| customer.id),
        },
    )
    .await
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
