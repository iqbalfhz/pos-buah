use app::models::{Product, STORE_TIMEZONE, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn pemilik_print_price_labels_with_todays_changes_ticked(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    app.travel_to(store_time(21, 9, 0));
    app.post("/products")
        .acting_as(&pemilik)
        .form([("name", "Jeruk Medan"), ("sell_by", "berat"), ("price", "30000")])
        .await
        .assert_redirect_to("/products");
    let jeruk = Product::query().first_or_fail().await?;
    let apel = create!(Product::factory() {
        name: "Apel Fuji",
        code: 3_u16,
        wholesale_price: 27_000,
        wholesale_min_gram: 5_000,
    })
    .await?;
    let mangga = create!(Product::factory() { name: "Mangga" }).await?;
    create!(Product::factory().inactive() { name: "Salak" }).await?;

    // Still 21 December in UTC, but already the store's 22nd. Jeruk keeps its price, so it isn't a change.
    app.travel_to(store_time(22, 6, 30));
    app.put("/prices")
        .acting_as(&pemilik)
        .json(json!({ "products": [
            { "id": jeruk.id, "price": 30_000 },
            { "id": apel.id, "price": 31_000, "wholesale_price": 28_000, "wholesale_min_gram": 5_000 },
        ]}))
        .await
        .assert_redirect();
    app.travel_to(store_time(22, 10, 0));

    app.get("/price-labels")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("PriceLabels/Show")
        .equals("paper_width", "58")
        .has_count("products", 3)
        .equals("products.0.id", apel.id)
        .equals("products.0.code", 3)
        .equals("products.0.price", 31_000)
        .equals("products.0.wholesale_price", 28_000)
        .equals("products.0.wholesale_min_gram", 5_000)
        .equals("products.0.changed_today", true)
        .equals("products.1.id", jeruk.id)
        .equals("products.1.changed_today", false)
        .equals("products.2.id", mangga.id)
        .equals("products.2.changed_today", false);

    let kasir = User::factory().on_shift().create().await?;
    app.get("/price-labels").acting_as(&kasir).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_product_added_today_is_ticked(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    app.travel_to(store_time(22, 9, 0));
    app.post("/products")
        .acting_as(&pemilik)
        .form([("name", "Jeruk Medan"), ("sell_by", "berat"), ("price", "30000")])
        .await
        .assert_redirect_to("/products");

    app.get("/price-labels")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.changed_today", true);

    Ok(())
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
