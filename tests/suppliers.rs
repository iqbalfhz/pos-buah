use app::actions;
use app::models::{Product, STORE_TIMEZONE, ShiftKind, StockMovement, StockPayment, Supplier, SupplierPayment, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

#[laravel::test]
async fn only_pemilik_manage_suppliers(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let supplier = Supplier::factory().create().await?;

    for url in [
        String::from("/suppliers"),
        String::from("/suppliers/create"),
        format!("/suppliers/{}", supplier.id),
        format!("/suppliers/{}/edit", supplier.id),
    ] {
        app.get(url).acting_as(&karyawan).await.assert_forbidden();
    }
    app.post("/suppliers")
        .acting_as(&karyawan)
        .form([("name", "Pak Darto")])
        .await
        .assert_forbidden();
    app.put(format!("/suppliers/{}", supplier.id))
        .acting_as(&karyawan)
        .form([("name", "Ganti"), ("is_active", "1")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn pemilik_add_and_change_suppliers(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.post("/suppliers")
        .acting_as(&pemilik)
        .form([
            ("name", "Pak Darto"),
            ("phone", "0812 1111 2222"),
            ("note", "Agen jeruk Medan"),
        ])
        .await
        .assert_redirect_to("/suppliers");
    app.post("/suppliers")
        .acting_as(&pemilik)
        .form([("name", "Pak Darto")])
        .await
        .assert_invalid(&["name"]);

    let supplier = Supplier::first_where(Supplier::name.eq("Pak Darto"))
        .await?
        .expect("the supplier should be added");
    assert_eq!(supplier.phone.as_deref(), Some("0812 1111 2222"));
    assert_eq!(supplier.note.as_deref(), Some("Agen jeruk Medan"));
    assert!(supplier.is_active);

    // An unticked "Aktif" box sends nothing, which turns the supplier off.
    app.put(format!("/suppliers/{}", supplier.id))
        .acting_as(&pemilik)
        .form([("name", "Pak Darto Medan")])
        .await
        .assert_redirect_to("/suppliers");

    let supplier = Supplier::find_or_fail(supplier.id).await?;
    assert_eq!(supplier.name, "Pak Darto Medan");
    assert!(!supplier.is_active);

    Ok(())
}

#[laravel::test]
async fn stock_entries_offer_active_suppliers_by_name(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let darto = create!(Supplier::factory() {
        name: "Pak Darto",
        phone: Some(String::from("0812")),
    })
    .await?;
    create!(Supplier::factory() { is_active: false }).await?;

    app.get("/stock-entries/create")
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .component("StockEntries/Create")
        .has_count("suppliers", 1)
        .equals("suppliers.0.id", darto.id)
        .equals("suppliers.0.name", "Pak Darto")
        .missing("suppliers.0.phone");

    Ok(())
}

#[laravel::test]
async fn a_stock_entry_comes_from_an_active_supplier(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;
    let darto = create!(Supplier::factory() { name: "Pak Darto" }).await?;
    let retired = create!(Supplier::factory() { is_active: false }).await?;
    let entry = |supplier_id: Value, payment: Value| {
        json!({
            "product_id": jeruk.id,
            "quantity": 10_000,
            "cost": 150_000,
            "supplier_id": supplier_id,
            "payment": payment,
        })
    };

    app.post("/stock-entries")
        .acting_as(&karyawan)
        .json(entry(json!(darto.id), json!("lunas")))
        .await
        .assert_redirect_to("/stock-entries/create");
    for supplier_id in [json!(retired.id), json!(null)] {
        app.post("/stock-entries")
            .acting_as(&karyawan)
            .json(entry(supplier_id, json!("lunas")))
            .await
            .assert_invalid(&["supplier_id"]);
    }
    app.post("/stock-entries")
        .acting_as(&karyawan)
        .json(entry(json!(darto.id), json!("nanti")))
        .await
        .assert_invalid(&["payment"]);

    let entries = StockMovement::query().get().await?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].supplier_id, Some(darto.id));
    // The name as it was that day, for the stock card.
    assert_eq!(entries[0].supplier_name.as_deref(), Some("Pak Darto"));
    assert!(!entries[0].on_credit);
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 10_000);

    Ok(())
}

#[laravel::test]
async fn stock_bought_on_credit_is_owed_to_its_supplier(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().create().await?;
    let jeruk = create!(Product::factory() { name: "Jeruk Medan" }).await?;
    let parsel = Product::factory().paket().create().await?;
    let darto = create!(Supplier::factory() { name: "Pak Darto" }).await?;
    let sri = create!(Supplier::factory() { name: "Bu Sri" }).await?;
    let ani = create!(Supplier::factory() { name: "Bu Ani" }).await?;

    app.travel_to(store_time(20, 9, 0));
    actions::stock::receive(&karyawan, jeruk.id, 10_000, 150_000, 0, &darto, StockPayment::Tempo).await?;
    actions::stock::receive(&karyawan, jeruk.id, 5_000, 80_000, 0, &ani, StockPayment::Lunas).await?;
    app.travel_to(store_time(22, 21, 0));
    actions::stock::receive(&pemilik, parsel.id, 2, 400_000, 0, &sri, StockPayment::Tempo).await?;
    actions::stock::receive(&pemilik, jeruk.id, 2_000, 30_000, 0, &darto, StockPayment::Tempo).await?;
    app.travel_to(store_time(23, 8, 0));

    // Longest unpaid first, and suppliers owed nothing last.
    app.get("/suppliers")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Suppliers/Index")
        .has_count("suppliers", 3)
        .equals("suppliers.0.name", "Pak Darto")
        .equals("suppliers.0.debt", 180_000)
        .equals("suppliers.0.debt_days", 3)
        .equals("suppliers.1.name", "Bu Sri")
        .equals("suppliers.1.debt", 400_000)
        .equals("suppliers.1.debt_days", 1)
        .equals("suppliers.2.name", "Bu Ani")
        .equals("suppliers.2.debt", 0)
        .equals("suppliers.2.debt_days", json!(null));

    app.get(format!("/suppliers/{}", darto.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Suppliers/Show")
        .equals("supplier.name", "Pak Darto")
        .equals("debt", 180_000)
        .has_count("unpaid_stock_in", 2)
        .equals("unpaid_stock_in.0.product_name", "Jeruk Medan")
        .equals("unpaid_stock_in.0.sell_by", "berat")
        .equals("unpaid_stock_in.0.quantity", 10_000)
        .equals("unpaid_stock_in.0.cost", 150_000)
        .equals("unpaid_stock_in.0.remaining", 150_000)
        .equals("unpaid_stock_in.1.cost", 30_000);

    Ok(())
}

#[laravel::test]
async fn pemilik_pay_suppliers_from_the_drawer_or_outside_it(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let mut shift = actions::shifts::open(&kasir, ShiftKind::Shift2, 100_000).await?;
    let jeruk = Product::factory().create().await?;
    let darto = Supplier::factory().create().await?;
    actions::stock::receive(&kasir, jeruk.id, 10_000, 300_000, 0, &darto, StockPayment::Tempo).await?;

    for (amount, from_drawer) in [(60_000, true), (200_000, false)] {
        pay(&app, &pemilik, &darto, amount, from_drawer)
            .await
            .assert_redirect_to(format!("/suppliers/{}", darto.id));
    }

    let payments = SupplierPayment::query().order_by(SupplierPayment::id).get().await?;
    assert_eq!(payments.len(), 2);
    assert_eq!(payments[0].shift_id, Some(shift.id));
    assert_eq!(payments[1].shift_id, None);
    assert!(payments.iter().all(|payment| payment.user_id == pemilik.id));
    assert_eq!(darto.debt().await?, 40_000);
    // Only the cash from the drawer leaves it.
    assert_eq!(shift.expected_cash().await?, 40_000);

    app.get(format!("/suppliers/{}", darto.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("debt", 40_000)
        .equals("unpaid_stock_in.0.remaining", 40_000)
        .has_count("payments", 2)
        .equals("payments.0.amount", 200_000)
        .equals("drawer.cashier", kasir.name.as_str())
        .equals("drawer.expected_cash", 40_000);

    actions::shifts::close(&mut shift, Some(40_000)).await?;
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("drawer.paid_to_suppliers", 60_000)
        .equals("drawer.expected_cash", 40_000)
        .equals("drawer.cash_difference", 0);
    app.get(format!("/suppliers/{}", darto.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("drawer", json!(null));

    Ok(())
}

#[laravel::test]
async fn payments_pay_off_the_oldest_stock_first(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    let darto = Supplier::factory().create().await?;

    app.travel_to(store_time(20, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &darto, StockPayment::Tempo).await?;
    app.travel_to(store_time(22, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 2_000, 30_000, 0, &darto, StockPayment::Tempo).await?;
    actions::supplier_payments::record(&pemilik, None, &darto, 160_000).await?;
    app.travel_to(store_time(23, 9, 0));

    app.get(format!("/suppliers/{}", darto.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("debt", 20_000)
        .has_count("unpaid_stock_in", 1)
        .equals("unpaid_stock_in.0.cost", 30_000)
        .equals("unpaid_stock_in.0.remaining", 20_000);
    // The debt's age follows the oldest stock not paid off.
    app.get("/suppliers")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("suppliers.0.debt_days", 1);

    Ok(())
}

#[laravel::test]
async fn a_payment_is_no_more_than_the_debt_or_the_drawer(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let mut shift = actions::shifts::open(&kasir, ShiftKind::Shift2, 50_000).await?;
    let jeruk = Product::factory().create().await?;
    let darto = Supplier::factory().create().await?;
    actions::stock::receive(&kasir, jeruk.id, 10_000, 300_000, 0, &darto, StockPayment::Tempo).await?;

    for (amount, from_drawer) in [(0, false), (300_001, false), (50_001, true)] {
        pay(&app, &pemilik, &darto, amount, from_drawer)
            .await
            .assert_invalid(&["amount"]);
    }

    actions::shifts::close(&mut shift, Some(50_000)).await?;
    pay(&app, &pemilik, &darto, 10_000, true)
        .await
        .assert_invalid(&["from_drawer"]);

    assert_eq!(SupplierPayment::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn karyawan_cannot_pay_suppliers(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;
    let darto = Supplier::factory().create().await?;
    actions::stock::receive(&karyawan, jeruk.id, 10_000, 300_000, 0, &darto, StockPayment::Tempo).await?;
    let payment = actions::supplier_payments::record(&pemilik, None, &darto, 10_000).await?;

    pay(&app, &karyawan, &darto, 10_000, true).await.assert_forbidden();
    app.get(format!("/supplier-payments/{}", payment.id))
        .acting_as(&karyawan)
        .await
        .assert_forbidden();
    cancel(&app, &karyawan, &payment, "Salah catat")
        .await
        .assert_forbidden();

    assert_eq!(darto.debt().await?, 290_000);

    Ok(())
}

#[laravel::test]
async fn a_cancelled_payment_puts_the_debt_and_the_cash_back(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift2, 100_000).await?;
    let jeruk = Product::factory().create().await?;
    let darto = Supplier::factory().create().await?;
    actions::stock::receive(&kasir, jeruk.id, 10_000, 300_000, 0, &darto, StockPayment::Tempo).await?;
    let payment = actions::supplier_payments::record(&pemilik, Some(&shift), &darto, 60_000).await?;

    cancel(&app, &pemilik, &payment, "").await.assert_invalid(&["reason"]);
    cancel(&app, &pemilik, &payment, "Salah catat")
        .await
        .assert_redirect_to(format!("/supplier-payments/{}", payment.id));
    cancel(&app, &pemilik, &payment, "Lagi")
        .await
        .assert_invalid(&["reason"]);

    let payment = SupplierPayment::find_or_fail(payment.id).await?;
    assert!(payment.cancelled_at.is_some());
    assert_eq!(payment.cancelled_by, Some(pemilik.id));
    assert_eq!(payment.cancel_reason.as_deref(), Some("Salah catat"));
    assert_eq!(darto.debt().await?, 300_000);
    assert_eq!(shift.expected_cash().await?, 100_000);

    app.get(format!("/supplier-payments/{}", payment.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("SupplierPayments/Show")
        .equals("supplier", darto.name.as_str())
        .equals("paid_by", pemilik.name.as_str())
        .equals("drawer.cashier", kasir.name.as_str())
        .equals("cancelling.by", pemilik.name.as_str())
        .equals("cancelling.reason", "Salah catat");

    Ok(())
}

async fn pay(app: &Application, user: &User, supplier: &Supplier, amount: u32, from_drawer: bool) -> TestResponse {
    app.post("/supplier-payments")
        .acting_as(user)
        .json(json!({ "supplier_id": supplier.id, "amount": amount, "from_drawer": from_drawer }))
        .await
}

async fn cancel(app: &Application, user: &User, payment: &SupplierPayment, reason: &str) -> TestResponse {
    app.post(format!("/supplier-payments/{}/cancellations", payment.id))
        .acting_as(user)
        .json(json!({ "reason": reason }))
        .await
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
