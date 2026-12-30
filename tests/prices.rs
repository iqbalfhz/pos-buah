use app::actions;
use app::models::{PriceChange, Product, STORE_TIMEZONE, StockMovement, StockPayment, Supplier, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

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
    assert_eq!(PriceChange::query().count().await?, 0);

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
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    app.travel_to(store_time(22, 9, 0));
    // 2,5 kg for Rp40.001 is Rp16.000,40 a kg, and 3 paket for Rp200.000 is Rp66.666,67 each.
    actions::stock::receive(&pemilik, jeruk.id, 2_500, 40_001, 0, &sri, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, parsel.id, 3, 200_000, 0, &toko_parsel, StockPayment::Lunas).await?;
    // Throwing fruit away buys nothing.
    actions::stock::discard(&pemilik, apel.id, 500, "busuk").await?;

    app.get("/prices/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.last_purchase", json!(null))
        .equals("products.1.last_purchase.unit_cost", 16_000)
        .equals("products.1.last_purchase.includes_transport", false)
        .equals(
            "products.1.last_purchase.bought_at",
            json!(store_time(22, 9, 0).timestamp()),
        )
        .equals("products.2.last_purchase.unit_cost", 66_667)
        .equals("products.3.last_purchase", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_last_purchase_holds_its_ongkos_while_suppliers_compare_by_price(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let sri = create!(Supplier::factory() { name: "Bu Sri" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 160_000, 0, &sri, StockPayment::Lunas).await?;
    // Rp15.000 a kg from Pak Budi, and Rp2.000 a kg to bring it in.
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 20_000, &budi, StockPayment::Lunas).await?;

    app.get("/prices/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.last_purchase.unit_cost", 17_000)
        .equals("products.0.last_purchase.includes_transport", true)
        .equals("products.0.supplier_prices.0.supplier_name", "Pak Budi")
        .equals("products.0.supplier_prices.0.unit_cost", 15_000)
        .equals("products.0.supplier_prices.1.unit_cost", 16_000);

    Ok(())
}

#[laravel::test]
async fn a_cancelled_stock_entry_is_not_the_last_purchase(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, jeruk.id, 2_000, 40_000, 0, &budi, StockPayment::Lunas).await?;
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
async fn the_price_page_compares_suppliers_of_the_last_30_days(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let sri = create!(Supplier::factory() { name: "Bu Sri" }).await?;
    let joko = create!(Supplier::factory() { name: "Pak Joko" }).await?;
    let lama = create!(Supplier::factory() { name: "Toko Lama" }).await?;
    let toko_parsel = create!(Supplier::factory() { name: "Toko Parsel" }).await?;
    let ani = create!(Supplier::factory() { name: "Bu Ani" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = create!(Product::factory() { name: "Jeruk Medan" }).await?;
    let parsel = create!(Product::factory().paket() { name: "Parsel Buah" }).await?;
    create!(Product::factory() { name: "Semangka" }).await?;

    // The 31st compares 2 to 31 December, so the cheapest price, on the 1st, is too old.
    app.travel_to(store_time(1, 21, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 100_000, 0, &lama, StockPayment::Lunas).await?;
    app.travel_to(store_time(2, 8, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 200_000, 0, &joko, StockPayment::Lunas).await?;
    // Each supplier's latest price counts, and a cancelled one doesn't.
    app.travel_to(store_time(10, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 170_000, 0, &sri, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, parsel.id, 3, 200_000, 0, &toko_parsel, StockPayment::Lunas).await?;
    // The same price puts names in order.
    actions::stock::receive(&pemilik, parsel.id, 3, 200_000, 0, &ani, StockPayment::Lunas).await?;
    // Entries typed before suppliers were kept may have none to compare.
    app.travel_to(store_time(15, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 90_000, 0, &budi, StockPayment::Lunas).await?;
    let mut nameless = StockMovement::query()
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await?;
    update!(nameless {
        supplier_id: None::<u64>,
        supplier_name: None::<String>,
    })
    .await?;
    app.travel_to(store_time(20, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 80_000, 0, &sri, StockPayment::Tempo).await?;
    // Giving some back later is no newer price.
    let sri_entry = StockMovement::query()
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await?;
    app.travel_to(store_time(22, 9, 0));
    actions::stock::return_to_supplier(&pemilik, &sri_entry, 1_000, "Busuk", None).await?;
    app.travel_to(store_time(28, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 2_000, 36_000, 0, &budi, StockPayment::Lunas).await?;
    app.travel_to(store_time(30, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 120_000, 0, &budi, StockPayment::Lunas).await?;
    let mistake = StockMovement::query()
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await?;
    actions::stock::cancel_entry(&pemilik, &mistake, "Salah harga").await?;

    app.travel_to(store_time(31, 9, 0));
    app.get("/prices/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals(
            "products.0.supplier_prices",
            json!([
                { "supplier_name": "Bu Sri", "unit_cost": 16_000, "bought_at": store_time(20, 9, 0).timestamp() },
                { "supplier_name": "Pak Budi", "unit_cost": 18_000, "bought_at": store_time(28, 9, 0).timestamp() },
                { "supplier_name": "Pak Joko", "unit_cost": 20_000, "bought_at": store_time(2, 8, 0).timestamp() },
            ]),
        )
        .equals(
            "products.1.supplier_prices",
            json!([
                { "supplier_name": "Bu Ani", "unit_cost": 66_667, "bought_at": store_time(10, 9, 0).timestamp() },
                { "supplier_name": "Toko Parsel", "unit_cost": 66_667, "bought_at": store_time(10, 9, 0).timestamp() },
            ]),
        )
        .equals("products.2.supplier_prices", json!([]));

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

#[laravel::test]
async fn a_new_product_keeps_the_price_it_was_added_with(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    add_jeruk(&app, &pemilik).await;

    let jeruk = Product::query().first_or_fail().await?;
    let change = PriceChange::query().first_or_fail().await?;
    assert_eq!((change.product_id, change.user_id), (jeruk.id, pemilik.id));
    assert_eq!(
        (
            change.previous_price,
            change.price,
            change.wholesale_price,
            change.avg_cost
        ),
        (None, 30_000, None, 0)
    );

    Ok(())
}

#[laravel::test]
async fn saving_prices_keeps_each_change_with_the_cost_at_the_time(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = create!(Product::factory() {
        price: 30_000,
        wholesale_price: 27_000,
        wholesale_min_gram: 5_000,
        avg_cost: 20_000_u32,
    })
    .await?;
    let semangka = create!(Product::factory() {
        price: 25_000,
        wholesale_price: 22_000,
        wholesale_min_gram: 5_000,
    })
    .await?;
    let mangga = create!(Product::factory() {
        price: 25_000,
        wholesale_price: 22_000,
        wholesale_min_gram: 5_000,
    })
    .await?;
    let apel = create!(Product::factory() { price: 40_000 }).await?;

    app.put("/prices")
        .acting_as(&pemilik)
        .json(json!({ "products": [
            { "id": jeruk.id, "price": 32_000, "wholesale_price": 28_000, "wholesale_min_gram": 5_000 },
            { "id": semangka.id, "price": 25_000, "wholesale_price": 21_000, "wholesale_min_gram": 5_000 },
            { "id": mangga.id, "price": 25_000, "wholesale_price": 22_000, "wholesale_min_gram": 3_000 },
            { "id": apel.id, "price": 40_000 },
        ]}))
        .await
        .assert_redirect_to("/prices/edit");

    // Apel kept its price, so only the other three changed.
    let changes = PriceChange::query().order_by(PriceChange::id).get().await?;
    let products: Vec<u64> = changes.iter().map(|change| change.product_id).collect();
    assert_eq!(products, [jeruk.id, semangka.id, mangga.id]);
    let jeruk_change = &changes[0];
    assert_eq!(
        (jeruk_change.previous_price, jeruk_change.price),
        (Some(30_000), 32_000)
    );
    assert_eq!(
        (jeruk_change.previous_wholesale_price, jeruk_change.wholesale_price),
        (Some(27_000), Some(28_000))
    );
    assert_eq!(jeruk_change.avg_cost, 20_000);
    assert!(changes.iter().all(|change| change.user_id == pemilik.id));
    let mangga_change = &changes[2];
    assert_eq!(
        (
            mangga_change.previous_wholesale_min_gram,
            mangga_change.wholesale_min_gram
        ),
        (Some(5_000), Some(3_000))
    );

    Ok(())
}

#[laravel::test]
async fn pemilik_see_a_products_price_history_newest_first(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    app.travel_to(store_time(21, 9, 0));
    add_jeruk(&app, &pemilik).await;
    let jeruk = Product::query().first_or_fail().await?;
    let apel = Product::factory().create().await?;
    app.travel_to(store_time(22, 9, 0));
    app.put("/prices")
        .acting_as(&pemilik)
        .json(json!({ "products": [
            { "id": jeruk.id, "price": 32_000 },
            { "id": apel.id, "price": 1_000 },
        ]}))
        .await
        .assert_redirect();

    app.get(format!("/products/{}/prices", jeruk.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Products/Prices/Index")
        .equals("product.id", jeruk.id)
        .has_count("changes", 2)
        .equals("changes.0.previous_price", 30_000)
        .equals("changes.0.price", 32_000)
        .equals("changes.0.by", pemilik.name.as_str())
        .equals("changes.1.previous_price", Value::Null);
    app.get(format!("/products/{}/prices", jeruk.id))
        .acting_as(&kasir)
        .await
        .assert_forbidden();

    Ok(())
}

async fn add_jeruk(app: &Application, pemilik: &User) {
    app.post("/products")
        .acting_as(pemilik)
        .form([("name", "Jeruk Medan"), ("sell_by", "berat"), ("price", "30000")])
        .await
        .assert_redirect_to("/products");
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
