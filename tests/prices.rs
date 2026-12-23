use app::actions;
use app::models::{Product, STORE_TIMEZONE, StockMovement, StockPayment, Supplier, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn karyawan_cannot_change_prices(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;

    app.get("/prices/edit").acting_as(&karyawan).await.assert_forbidden();
    app.put("/prices")
        .acting_as(&karyawan)
        .json(json!({ "products": [] }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_price_page_lists_only_active_products(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    create!(Product::factory() { name: "Apel Malang" }).await?;
    Product::factory().inactive().create().await?;

    app.get("/prices/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Prices/Edit")
        .has_count("products", 1)
        .equals("products.0.name", "Apel Malang");

    Ok(())
}

#[laravel::test]
async fn pemilik_saves_several_prices_at_once(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    let apel = create!(Product::factory() {
        price: 30_000,
        wholesale_price: 27_000,
        wholesale_min_gram: 5_000,
    })
    .await?;
    let parsel = Product::factory().paket().create().await?;

    // Inertia forms send every value as text, and blank inputs as empty strings...
    app.put("/prices")
        .acting_as(&pemilik)
        .json(json!({ "products": [
            { "id": jeruk.id.to_string(), "price": "32000", "wholesale_price": "28000", "wholesale_min_gram": "5000" },
            { "id": apel.id.to_string(), "price": "31000", "wholesale_price": "", "wholesale_min_gram": "" },
            { "id": parsel.id.to_string(), "price": "45000", "wholesale_price": "", "wholesale_min_gram": "" },
        ]}))
        .await
        .assert_redirect_to("/prices/edit");

    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!(
        (jeruk.price, jeruk.wholesale_price, jeruk.wholesale_min_gram),
        (32_000, Some(28_000), Some(5_000))
    );

    let apel = Product::find_or_fail(apel.id).await?;
    assert_eq!(
        (apel.price, apel.wholesale_price, apel.wholesale_min_gram),
        (31_000, None, None)
    );

    assert_eq!(Product::find_or_fail(parsel.id).await?.price, 45_000);

    Ok(())
}

#[laravel::test]
async fn wholesale_must_be_cheaper_and_complete(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = create!(Product::factory() { price: 30_000 }).await?;
    let apel = Product::factory().create().await?;

    app.put("/prices")
        .acting_as(&pemilik)
        .json(json!({ "products": [
            { "id": jeruk.id, "price": 30_000, "wholesale_price": 30_000, "wholesale_min_gram": 5_000 },
            { "id": apel.id, "price": 25_000, "wholesale_price": 22_000 },
        ]}))
        .await
        .assert_invalid(&["products.0.wholesale_price", "products.1.wholesale_min_gram"]);

    Ok(())
}

#[laravel::test]
async fn a_paket_with_wholesale_saves_nothing(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = create!(Product::factory() { price: 30_000 }).await?;
    let parsel = Product::factory().paket().create().await?;

    app.put("/prices")
        .acting_as(&pemilik)
        .json(json!({ "products": [
            { "id": jeruk.id, "price": 31_000 },
            { "id": parsel.id, "price": 45_000, "wholesale_price": 40_000, "wholesale_min_gram": 1_000 },
        ]}))
        .await
        .assert_invalid(&["products.1.wholesale_price"]);

    assert_eq!(Product::find_or_fail(jeruk.id).await?.price, 30_000);

    Ok(())
}

#[laravel::test]
async fn the_price_page_shows_what_the_last_stock_in_cost(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let sri = create!(Supplier::factory() { name: "Bu Sri" }).await?;
    let toko_parsel = create!(Supplier::factory() { name: "Toko Parsel" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let apel = create!(Product::factory() { name: "Apel Malang" }).await?;
    let jeruk = create!(Product::factory() { name: "Jeruk Medan" }).await?;
    let parsel = create!(Product::factory().paket() { name: "Parsel Buah" }).await?;
    create!(Product::factory() { name: "Semangka" }).await?;

    app.travel_to(store_time(21, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, &budi, StockPayment::Lunas).await?;
    app.travel_to(store_time(22, 9, 0));
    // 2,5 kg for Rp40.001 is Rp16.000,40 a kg, and 3 paket for Rp200.000 is Rp66.666,67 each.
    actions::stock::receive(&pemilik, jeruk.id, 2_500, 40_001, &sri, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, parsel.id, 3, 200_000, &toko_parsel, StockPayment::Lunas).await?;
    // Throwing fruit away buys nothing.
    actions::stock::discard(&pemilik, apel.id, 500, "busuk").await?;

    app.get("/prices/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.last_purchase", json!(null))
        .equals("products.1.last_purchase.unit_cost", 16_000)
        .equals(
            "products.1.last_purchase.bought_at",
            json!(store_time(22, 9, 0).timestamp()),
        )
        .equals("products.2.last_purchase.unit_cost", 66_667)
        .equals("products.3.last_purchase", json!(null));

    Ok(())
}

#[laravel::test]
async fn a_cancelled_stock_entry_is_not_the_last_purchase(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, jeruk.id, 2_000, 40_000, &budi, StockPayment::Lunas).await?;
    let mistake = StockMovement::query()
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await?;
    actions::stock::cancel_entry(&pemilik, &mistake, "Salah harga").await?;

    app.get("/prices/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.last_purchase.unit_cost", 15_000);

    Ok(())
}

#[laravel::test]
async fn a_price_below_cost_still_saves(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    // Fruit about to go bad sells cheap on purpose, so the page only marks the loss.
    let jeruk = create!(Product::factory() {
        price: 20_000_u32,
        avg_cost: 15_000_u32,
    })
    .await?;

    app.put("/prices")
        .acting_as(&pemilik)
        .json(json!({ "products": [{ "id": jeruk.id, "price": 12_000 }] }))
        .await
        .assert_redirect_to("/prices/edit");

    assert_eq!(Product::find_or_fail(jeruk.id).await?.price, 12_000);

    Ok(())
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
