use app::models::{Customer, PaymentMethod, Product, Sale, Shift, User};
use laravel::model::create;
use laravel::str;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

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

    app.post(format!("/sales/{}/voids", sale.id))
        .acting_as(&kasir)
        .json(json!({ "reason": "Salah pilih pelanggan" }))
        .await
        .assert_redirect();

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
            json!({ "cash": 0, "qris": 10_000, "transfer": 0, "bon": 20_000 }),
        );

    Ok(())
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
