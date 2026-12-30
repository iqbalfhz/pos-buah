use app::actions;
use app::models::{
    Customer, DebtPayment, PaymentMethod, Product, STORE_TIMEZONE, Sale, Settings, Shift, ShiftKind, User,
};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn a_bon_sale_adds_to_what_the_customer_owes(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = jeruk().await?;
    let siti = create!(Customer::factory() { name: "Bu Siti", debt_limit: Some(500_000_u32) }).await?;

    bon(&app, &kasir, &siti, &jeruk, 1_000).await.assert_redirect();
    let first = Sale::query().latest(Sale::id).first_or_fail().await?;
    bon(&app, &kasir, &siti, &jeruk, 2_000).await.assert_redirect();

    let second = Sale::query().latest(Sale::id).first_or_fail().await?;
    assert_eq!(second.payment_method, PaymentMethod::Bon);
    assert_eq!(second.customer_id, Some(siti.id));
    // The receipt prints what Bu Siti owes once this sale is on it...
    assert_eq!(
        (first.customer_debt, second.customer_debt),
        (Some(20_000), Some(60_000))
    );
    assert_eq!((second.paid_amount, second.change_amount), (40_000, 0));

    app.get(format!("/sales/{}", second.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("bon", json!({ "customer": "Bu Siti", "debt": 60_000 }));
    // ...and nothing went into the drawer.
    let shift = Shift::open_for(&kasir)
        .await?
        .expect("the cashier should have an open shift");
    assert_eq!(shift.expected_cash().await?, 0);

    app.get("/customers")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("customers.0.debt", 60_000);

    Ok(())
}

#[laravel::test]
async fn bon_stays_within_the_customer_limit(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = create!(Customer::factory() { debt_limit: Some(50_000_u32) }).await?;
    let darto = Customer::factory().create().await?;

    bon(&app, &kasir, &siti, &jeruk, 2_000).await.assert_redirect();
    bon(&app, &kasir, &siti, &jeruk, 1_000)
        .await
        .assert_invalid(&["customer_id"]);
    assert_eq!(Sale::query().count().await?, 1);
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 8_000);

    // Without a limit, any amount goes.
    bon(&app, &kasir, &darto, &jeruk, 50_000).await.assert_redirect();
    assert_eq!(Sale::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn bon_needs_an_active_customer_and_only_bon_has_one(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;
    let inactive = create!(Customer::factory() { is_active: false }).await?;
    let sell = |payment_method: &str, customer_id: Option<u64>| {
        app.post("/sales").acting_as(&kasir).json(json!({
            "uuid": str::uuid(),
            "payment_method": payment_method,
            "customer_id": customer_id,
            "items": [{ "product_id": jeruk.id, "quantity": 1_000 }],
        }))
    };

    sell("bon", None).await.assert_invalid(&["customer_id"]);
    sell("bon", Some(inactive.id)).await.assert_invalid(&["customer_id"]);
    sell("qris", Some(siti.id)).await.assert_invalid(&["customer_id"]);
    assert_eq!(Sale::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn voiding_a_bon_sale_takes_it_off_the_debt(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = create!(Customer::factory() { debt_limit: Some(20_000_u32) }).await?;

    bon(&app, &kasir, &siti, &jeruk, 1_000).await;
    let sale = Sale::query().first_or_fail().await?;
    assert_eq!(siti.debt().await?, 20_000);

    void(&app, &kasir, &sale).await.assert_redirect();

    assert_eq!(siti.debt().await?, 0);
    bon(&app, &kasir, &siti, &jeruk, 1_000).await.assert_redirect();

    Ok(())
}

#[laravel::test]
async fn the_cashier_picks_from_customers_who_may_bon(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = create!(Customer::factory() { name: "Bu Siti", phone: Some(String::from("0812")), debt_limit: Some(500_000_u32) }).await?;
    create!(Customer::factory() { name: "Pak Darto" }).await?;
    create!(Customer::factory() { name: "Mbak Rani", debt_limit: Some(0_u32) }).await?;
    create!(Customer::factory() { name: "Mas Joko", is_active: false }).await?;
    bon(&app, &kasir, &siti, &jeruk, 1_000).await;

    app.get("/sales/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .has_count("customers", 2)
        .equals(
            "customers.0",
            json!({ "id": siti.id, "name": "Bu Siti", "debt": 20_000, "debt_limit": 500_000 }),
        )
        .equals("customers.1.name", "Pak Darto");

    Ok(())
}

#[laravel::test]
async fn bon_counts_as_sales_but_not_as_money_in(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;

    bon(&app, &pemilik, &siti, &jeruk, 1_000).await;
    app.post("/sales")
        .acting_as(&pemilik)
        .json(json!({
            "uuid": str::uuid(),
            "payment_method": "qris",
            "items": [{ "product_id": jeruk.id, "quantity": 500 }],
        }))
        .await;

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 30_000)
        .equals(
            "payments",
            json!({ "cash": 0, "qris": 10_000, "transfer": 0, "bon": 20_000, "bon_paid": 0, "deposits": 0, "deposits_used": 0, "refunds": 0 }),
        );

    Ok(())
}

#[laravel::test]
async fn customers_pay_off_their_debt_bit_by_bit(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = create!(Customer::factory() { name: "Bu Siti" }).await?;
    bon(&app, &kasir, &siti, &jeruk, 3_000).await;

    let response = pay(&app, &kasir, &siti, 25_000, "cash").await;
    let first = DebtPayment::query().latest(DebtPayment::id).first_or_fail().await?;
    response.assert_redirect_to(format!("/debt-payments/{}", first.id));
    assert_eq!((first.amount, first.customer_debt), (25_000, 35_000));
    assert_eq!(siti.debt().await?, 35_000);
    app.get(format!("/debt-payments/{}", first.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("DebtPayments/Show")
        .equals("customer", "Bu Siti")
        .equals("payment.payment_method", "cash")
        .equals("payment.customer_debt", 35_000)
        .equals("can_cancel", true);

    // A customer who may no longer bon still pays off what they owe.
    let mut siti = siti;
    update!(siti { is_active: false }).await?;
    pay(&app, &kasir, &siti, 35_000, "transfer").await.assert_redirect();
    assert_eq!(siti.debt().await?, 0);

    app.get(format!("/customers/{}", siti.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("Customers/Show")
        .equals("debt", 0)
        .has_count("payments", 2)
        .equals("payments.0.amount", 35_000);

    Ok(())
}

#[laravel::test]
async fn a_payment_is_cash_qris_or_transfer_up_to_the_debt(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;
    bon(&app, &kasir, &siti, &jeruk, 1_000).await;

    pay(&app, &kasir, &siti, 20_001, "cash")
        .await
        .assert_invalid(&["amount"]);
    pay(&app, &kasir, &siti, 0, "cash").await.assert_invalid(&["amount"]);
    pay(&app, &kasir, &siti, 10_000, "bon")
        .await
        .assert_invalid(&["payment_method"]);
    assert_eq!(DebtPayment::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn only_cash_payments_go_into_the_drawer(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;
    bon(&app, &kasir, &siti, &jeruk, 3_000).await;
    let shift = Shift::open_for(&kasir)
        .await?
        .expect("the cashier should have an open shift");

    pay(&app, &kasir, &siti, 25_000, "cash").await;
    pay(&app, &kasir, &siti, 10_000, "qris").await;
    pay(&app, &kasir, &siti, 5_000, "transfer").await;

    let payments = DebtPayment::query().get().await?;
    assert!(payments.iter().all(|payment| payment.shift_id == Some(shift.id)));
    assert_eq!(shift.expected_cash().await?, 25_000);

    Ok(())
}

#[laravel::test]
async fn pemilik_without_a_shift_take_qris_and_transfer_but_not_cash(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;
    bon(&app, &kasir, &siti, &jeruk, 1_000).await;

    pay(&app, &pemilik, &siti, 5_000, "cash")
        .await
        .assert_invalid(&["payment_method"]);
    pay(&app, &pemilik, &siti, 5_000, "qris").await.assert_redirect();

    let payment = DebtPayment::query().first_or_fail().await?;
    assert_eq!((payment.user_id, payment.shift_id), (pemilik.id, None));
    assert_eq!(siti.debt().await?, 15_000);

    Ok(())
}

#[laravel::test]
async fn payments_are_money_in_on_the_day_they_are_paid(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;
    bon(&app, &pemilik, &siti, &jeruk, 1_000).await;

    app.travel_to(store_time(22, 10, 0));
    let kasir = User::factory().on_shift().create().await?;
    pay(&app, &pemilik, &siti, 15_000, "qris").await;
    pay(&app, &kasir, &siti, 5_000, "cash").await;

    app.get("/reports?date=2026-12-22")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 0)
        .equals(
            "payments",
            json!({ "cash": 5_000, "qris": 15_000, "transfer": 0, "bon": 0, "bon_paid": 20_000, "deposits": 0, "deposits_used": 0, "refunds": 0 }),
        );
    app.get("/reports?date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 20_000)
        .equals(
            "payments",
            json!({ "cash": 0, "qris": 0, "transfer": 0, "bon": 20_000, "bon_paid": 0, "deposits": 0, "deposits_used": 0, "refunds": 0 }),
        );
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("payments.bon_paid", 20_000);

    // Karyawan count only the money they took themselves.
    app.get("/reports").acting_as(&kasir).await.assert_inertia().equals(
        "payments",
        json!({ "cash": 5_000, "qris": 0, "transfer": 0, "bon": 0, "bon_paid": 5_000, "deposits": 0, "deposits_used": 0, "refunds": 0 }),
    );
    app.get("/")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("payments.cash", 5_000)
        .equals("payments.bon_paid", 5_000);

    Ok(())
}

#[laravel::test]
async fn cancelling_a_payment_puts_it_back_on_the_debt(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;
    bon(&app, &kasir, &siti, &jeruk, 1_000).await;
    pay(&app, &kasir, &siti, 20_000, "cash").await;
    let payment = DebtPayment::query().first_or_fail().await?;
    let shift = Shift::open_for(&kasir)
        .await?
        .expect("the cashier should have an open shift");

    let other = User::factory().on_shift().create().await?;
    cancel(&app, &other, &payment, "Salah catat").await.assert_forbidden();
    cancel(&app, &kasir, &payment, "  ").await.assert_invalid(&["reason"]);
    assert_eq!(siti.debt().await?, 0);

    cancel(&app, &kasir, &payment, "Uangnya belum diterima")
        .await
        .assert_redirect();

    let payment = DebtPayment::find_or_fail(payment.id).await?;
    assert!(payment.cancelled_at.is_some());
    assert_eq!(payment.cancelled_by, Some(kasir.id));
    assert_eq!(payment.cancel_reason.as_deref(), Some("Uangnya belum diterima"));
    assert_eq!(siti.debt().await?, 20_000);
    assert_eq!(shift.expected_cash().await?, 0);
    app.get("/reports")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("payments.cash", 0)
        .equals("payments.bon_paid", 0);
    // A payment is cancelled once.
    cancel(&app, &kasir, &payment, "Lagi").await.assert_invalid(&["reason"]);
    app.get(format!("/debt-payments/{}", payment.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_cancel", false)
        .equals("cancelling.by", kasir.name.as_str())
        .equals("cancelling.reason", "Uangnya belum diterima");

    Ok(())
}

#[laravel::test]
async fn karyawan_cancel_payments_only_while_that_shift_is_open(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;
    bon(&app, &kasir, &siti, &jeruk, 1_000).await;
    pay(&app, &kasir, &siti, 10_000, "qris").await;
    let payment = DebtPayment::query().first_or_fail().await?;

    let mut shift = Shift::open_for(&kasir)
        .await?
        .expect("the cashier should have an open shift");
    actions::shifts::close(&mut shift, None).await?;
    actions::shifts::open(&kasir, ShiftKind::Shift2, 0).await?;

    app.get(format!("/debt-payments/{}", payment.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_cancel", false);
    cancel(&app, &kasir, &payment, "Salah catat").await.assert_forbidden();

    cancel(&app, &pemilik, &payment, "Salah catat").await.assert_redirect();
    assert_eq!(siti.debt().await?, 20_000);

    Ok(())
}

#[laravel::test]
async fn payments_pay_off_the_oldest_bon_first(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;
    let mut sales = Vec::new();
    for grams in [500, 2_250, 1_500, 3_000] {
        bon(&app, &kasir, &siti, &jeruk, grams).await.assert_redirect();
        sales.push(Sale::query().latest(Sale::id).first_or_fail().await?);
    }
    let [small, older, voided, newer] = &sales[..] else {
        unreachable!("four bon were made");
    };
    void(&app, &kasir, voided).await.assert_redirect();
    pay(&app, &kasir, &siti, 35_000, "cash").await.assert_redirect();
    pay(&app, &kasir, &siti, 10_000, "qris").await.assert_redirect();
    let mistake = DebtPayment::query().latest(DebtPayment::id).first_or_fail().await?;
    cancel(&app, &kasir, &mistake, "Salah pelanggan")
        .await
        .assert_redirect();

    // Rp35.000 pays off the Rp10.000 bon and Rp25.000 of the Rp45.000 one. The voided bon is gone.
    let unpaid = |sale: &Sale, remaining: i64| {
        json!({
            "id": sale.id,
            "number": sale.number,
            "created_at": sale.created_at,
            "total": sale.total,
            "remaining": remaining,
        })
    };
    assert_eq!(small.total, 10_000);
    app.get(format!("/customers/{}", siti.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("debt", 80_000)
        .equals("unpaid_bon", json!([unpaid(older, 20_000), unpaid(newer, 60_000)]))
        .has("settings.business_name");
    app.get(format!("/customers/{}", siti.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .has_count("unpaid_bon", 2);

    Ok(())
}

#[laravel::test]
async fn pemilik_print_a_faktur_of_the_bon_left_unpaid(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = create!(Customer::factory() { name: "Bu Siti" }).await?;
    let mut sales = Vec::new();
    for grams in [500, 2_000, 1_500] {
        bon(&app, &kasir, &siti, &jeruk, grams).await.assert_redirect();
        sales.push(Sale::query().latest(Sale::id).first_or_fail().await?);
    }
    let [_paid_off, returned, untouched] = &sales[..] else {
        unreachable!("three bon were made");
    };
    // Half a kilo back takes Rp10.000 off the Rp40.000 bon. Rp15.000 pays off the Rp10.000 bon first.
    let item = &returned.items().await?[0];
    app.post(format!("/sales/{}/sale-returns", returned.id))
        .acting_as(&kasir)
        .json(json!({
            "reason": "Busuk",
            "items": [{ "sale_item_id": item.id, "quantity": 500, "discarded": true }],
        }))
        .await
        .assert_redirect();
    pay(&app, &kasir, &siti, 15_000, "cash").await.assert_redirect();
    let url = format!("/customers/{}/invoice", siti.id);

    app.get(&url)
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Customers/Invoice/Show")
        .equals("customer.name", "Bu Siti")
        .equals("debt", 25_000 + 30_000)
        .has_count("bon", 2)
        .equals("bon.0.number", returned.number.as_str())
        .equals("bon.0.total", 40_000)
        .equals("bon.0.returned", 10_000)
        .equals("bon.0.paid", 5_000)
        .equals("bon.0.remaining", 25_000)
        .has_count("bon.0.items", 1)
        .equals("bon.0.items.0.quantity", 2_000)
        .equals("bon.0.items.0.subtotal", 40_000)
        .missing("bon.0.items.0.cost")
        .equals("bon.1.number", untouched.number.as_str())
        .equals("bon.1.returned", 0)
        .equals("bon.1.paid", 0)
        .equals("bon.1.remaining", 30_000)
        .has("settings.business_name");
    app.get(&url).acting_as(&kasir).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_customer_list_shows_how_long_bon_has_gone_unpaid(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(1, 10, 0));
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = create!(Customer::factory() { name: "Bu Siti" }).await?;
    let rani = create!(Customer::factory() { name: "Mbak Rani" }).await?;
    let darto = create!(Customer::factory() { name: "Pak Darto" }).await?;
    bon(&app, &pemilik, &siti, &jeruk, 1_000).await.assert_redirect();
    bon(&app, &pemilik, &rani, &jeruk, 1_000).await.assert_redirect();
    pay(&app, &pemilik, &rani, 20_000, "qris").await.assert_redirect();
    // Still 7 December in UTC, but the store counts its own day.
    app.travel_to(store_time(8, 0, 30));
    bon(&app, &pemilik, &darto, &jeruk, 1_000).await.assert_redirect();
    app.travel_to(store_time(10, 10, 0));
    bon(&app, &pemilik, &siti, &jeruk, 2_000).await.assert_redirect();
    pay(&app, &pemilik, &siti, 20_000, "qris").await.assert_redirect();
    app.travel_to(store_time(15, 10, 0));
    bon(&app, &pemilik, &siti, &jeruk, 1_000).await.assert_redirect();

    // Bu Siti paid off her 1 December bon, so what she owes dates from 10 December. Mbak Rani owes nothing.
    app.travel_to(store_time(22, 10, 0));
    let kasir = User::factory().on_shift().create().await?;
    app.get("/customers")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("sort", "nama")
        .equals("customers.0.name", "Bu Siti")
        .equals("customers.0.debt_days", 12)
        .equals("customers.1.name", "Mbak Rani")
        .equals("customers.1.debt_days", json!(null))
        .equals("customers.2.name", "Pak Darto")
        .equals("customers.2.debt_days", 14)
        .equals("customers.2.is_overdue", false);
    app.get("/customers?sort=utang_terlama")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("sort", "utang_terlama")
        .equals("customers.0.name", "Pak Darto")
        .equals("customers.1.name", "Bu Siti")
        .equals("customers.2.name", "Mbak Rani");

    Ok(())
}

#[laravel::test]
async fn pemilik_are_reminded_of_bon_unpaid_too_long(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(7, 10, 0));
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let darto = create!(Customer::factory() { name: "Pak Darto" }).await?;
    let siti = create!(Customer::factory() { name: "Bu Siti" }).await?;
    bon(&app, &pemilik, &darto, &jeruk, 2_000).await.assert_redirect();
    app.travel_to(store_time(8, 10, 0));
    bon(&app, &pemilik, &siti, &jeruk, 1_000).await.assert_redirect();
    app.travel_to(store_time(22, 10, 0));

    // Two weeks by default: Pak Darto's bon is 15 days old, Bu Siti's only 14.
    for page in ["/", "/reports"] {
        app.get(page)
            .acting_as(&pemilik)
            .await
            .assert_inertia()
            .has_count("overdue_customers", 1)
            .equals("overdue_customers.0.name", "Pak Darto")
            .equals("overdue_customers.0.debt", 40_000)
            .equals("overdue_customers.0.debt_days", 15);
    }
    app.get("/customers")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("customers.0.name", "Bu Siti")
        .equals("customers.0.is_overdue", false)
        .equals("customers.1.name", "Pak Darto")
        .equals("customers.1.is_overdue", true);

    // Longest unpaid first, whatever their names.
    let mut settings = Settings::current().await?;
    update!(settings {
        debt_reminder_days: Some(13)
    })
    .await?;
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("overdue_customers", 2)
        .equals("overdue_customers.0.name", "Pak Darto")
        .equals("overdue_customers.1.name", "Bu Siti");

    update!(settings {
        debt_reminder_days: None
    })
    .await?;
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("overdue_customers", 0);

    let kasir = User::factory().on_shift().create().await?;
    for page in ["/", "/reports"] {
        app.get(page)
            .acting_as(&kasir)
            .await
            .assert_inertia()
            .missing("overdue_customers");
    }

    Ok(())
}

#[laravel::test]
async fn a_paid_bon_is_voided_only_after_its_payment_is_cancelled(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;
    bon(&app, &kasir, &siti, &jeruk, 1_000).await;
    let small = Sale::query().latest(Sale::id).first_or_fail().await?;
    bon(&app, &kasir, &siti, &jeruk, 2_000).await;
    let big = Sale::query().latest(Sale::id).first_or_fail().await?;
    pay(&app, &kasir, &siti, 30_000, "cash").await;
    let payment = DebtPayment::query().first_or_fail().await?;

    // Bu Siti owes Rp30.000, less than the Rp40.000 bon, so part of it was paid.
    void(&app, &kasir, &big).await.assert_invalid(&["reason"]);
    assert!(Sale::find_or_fail(big.id).await?.voided_at.is_none());
    void(&app, &kasir, &small).await.assert_redirect();
    assert_eq!(siti.debt().await?, 10_000);

    cancel(&app, &kasir, &payment, "Uangnya dikembalikan").await;
    void(&app, &kasir, &big).await.assert_redirect();
    assert_eq!(siti.debt().await?, 0);

    Ok(())
}

async fn pay(
    app: &Application,
    cashier: &User,
    customer: &Customer,
    amount: u32,
    payment_method: &str,
) -> TestResponse {
    app.post("/debt-payments")
        .acting_as(cashier)
        .json(json!({
            "customer_id": customer.id,
            "amount": amount,
            "payment_method": payment_method,
        }))
        .await
}

async fn cancel(app: &Application, cashier: &User, payment: &DebtPayment, reason: &str) -> TestResponse {
    app.post(format!("/debt-payments/{}/cancellations", payment.id))
        .acting_as(cashier)
        .json(json!({ "reason": reason }))
        .await
}

async fn void(app: &Application, cashier: &User, sale: &Sale) -> TestResponse {
    app.post(format!("/sales/{}/voids", sale.id))
        .acting_as(cashier)
        .json(json!({ "reason": "Salah pilih pelanggan" }))
        .await
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}

async fn bon(app: &Application, cashier: &User, customer: &Customer, product: &Product, quantity: u32) -> TestResponse {
    app.post("/sales")
        .acting_as(cashier)
        .json(json!({
            "uuid": str::uuid(),
            "payment_method": "bon",
            "customer_id": customer.id,
            "items": [{ "product_id": product.id, "quantity": quantity }],
        }))
        .await
}

/// Rp20.000 a kg, so each kg adds Rp20.000 to the bill.
async fn jeruk() -> laravel::Result<Product> {
    create!(Product::factory() {
        price: 20_000_u32,
        stock: 10_000,
    })
    .await
}
