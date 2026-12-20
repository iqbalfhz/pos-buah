use app::models::{Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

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
