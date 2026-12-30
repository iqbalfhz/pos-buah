use app::actions;
use app::actions::sales::{Payment, SaleLine};
use app::actions::stock::FruitPortion;
use app::models::{
    MovementKind, PaymentMethod, Product, STORE_TIMEZONE, Shift, ShiftKind, StockMovement, StockPayment, Supplier, User,
};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn stock_is_as_old_as_the_oldest_arrival_still_left(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = fruit("Jeruk").await?;
    let apel = fruit("Apel").await?;
    let pisang = fruit("Pisang").await?;
    let parsel = create!(Product::factory().paket() { name: "Parsel" }).await?;

    app.travel_to(store_time(12, 18, 10, 0));
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    receive(&pemilik, &jeruk, 10_000, &budi).await?;
    app.travel_to(store_time(12, 19, 10, 0));
    receive(&pemilik, &apel, 10_000, &budi).await?;
    app.travel_to(store_time(12, 20, 10, 0));
    pack(&pemilik, &parsel, 3, &apel, 1_500).await?;
    app.travel_to(store_time(12, 21, 23, 30));
    receive(&pemilik, &jeruk, 5_000, &budi).await?;
    // Still 21 December in UTC, but already the store's 22nd.
    app.travel_to(store_time(12, 22, 0, 30));
    receive(&pemilik, &pisang, 3_000, &budi).await?;
    app.travel_to(store_time(12, 22, 10, 0));
    sell(&pemilik, &shift, &[(&jeruk, 7_000), (&parsel, 1)]).await?;
    // Cancelled arrivals brought nothing that is still here.
    receive(&pemilik, &jeruk, 2_000, &budi).await?;
    actions::stock::cancel_entry(&pemilik, &latest(MovementKind::Masuk).await?, "Salah produk").await?;
    pack(&pemilik, &parsel, 2, &apel, 1_000).await?;
    actions::stock::cancel_packing(&pemilik, &latest(MovementKind::Packing).await?, "Salah buah").await?;

    // Jeruk sold 7 kg of 15, so 5 kg of the 21st and 3 kg of the 18th are left. Two of the 20th's
    // three parsel are left.
    app.get("/products")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.name", "Apel")
        .equals("products.0.stock_age", age(3, 8_500, false))
        .equals("products.1.name", "Jeruk")
        .equals("products.1.stock_age", age(4, 3_000, false))
        .equals("products.2.name", "Parsel")
        .equals("products.2.stock_age", age(2, 2, false))
        .equals("products.3.name", "Pisang")
        .equals("products.3.stock_age", age(0, 3_000, false));

    Ok(())
}

#[laravel::test]
async fn fruit_returned_to_its_supplier_never_stayed(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let apel = fruit("Apel").await?;
    let mangga = create!(Product::factory() { name: "Mangga", stock: 5_000 }).await?;

    app.travel_to(store_time(12, 12, 10, 0));
    receive(&pemilik, &mangga, 2_000, &budi).await?;
    let all_back = latest(MovementKind::Masuk).await?;
    actions::stock::return_to_supplier(&pemilik, &all_back, 2_000, "Busuk", Some(false)).await?;
    app.travel_to(store_time(12, 19, 10, 0));
    receive(&pemilik, &apel, 4_000, &budi).await?;
    app.travel_to(store_time(12, 22, 10, 0));
    receive(&pemilik, &apel, 5_000, &budi).await?;
    let today = latest(MovementKind::Masuk).await?;
    actions::stock::return_to_supplier(&pemilik, &today, 4_000, "Busuk", Some(false)).await?;
    // A cancelled return takes nothing off.
    let mistake = actions::stock::return_to_supplier(&pemilik, &today, 500, "Busuk", Some(false)).await?;
    actions::stock::cancel_supplier_return(&pemilik, &mistake, "Salah catat").await?;
    receive(&pemilik, &mangga, 3_000, &budi).await?;

    // Only 1 kg of today's apel is left, so the other 4 kg are from the 19th. Mangga's arrival of
    // the 12th all went back, so today's is the oldest traced.
    app.get("/products")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.stock_age", age(3, 4_000, false))
        .equals("products.1.stock_age", age(0, 5_000, true));

    Ok(())
}

#[laravel::test]
async fn stock_older_than_what_was_traced_is_older_than_the_oldest_arrival(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let durian = fruit("Durian").await?;
    let mangga = create!(Product::factory() { name: "Mangga", stock: 5_000 }).await?;
    create!(Product::factory() { name: "Melon", stock: 0 }).await?;
    create!(Product::factory() { name: "Nanas", stock: 3_000 }).await?;
    let rambutan = fruit("Rambutan").await?;
    let mut salak = fruit("Salak").await?;

    // 31 and 30 days before the 22nd: only the last 30 days are traced.
    app.travel_to(store_time(11, 21, 10, 0));
    receive(&pemilik, &durian, 4_000, &budi).await?;
    app.travel_to(store_time(11, 22, 10, 0));
    receive(&pemilik, &rambutan, 4_000, &budi).await?;
    receive(&pemilik, &salak, 4_000, &budi).await?;
    update!(salak { is_active: false }).await?;
    app.travel_to(store_time(12, 15, 10, 0));
    receive(&pemilik, &mangga, 1_000, &budi).await?;
    app.travel_to(store_time(12, 21, 10, 0));
    receive(&pemilik, &mangga, 2_000, &budi).await?;
    app.travel_to(store_time(12, 22, 10, 0));

    // Mangga had 5 kg before the 15th's 1 kg and the 21st's 2 kg. Melon has no stock, and Salak
    // isn't sold anymore.
    app.get("/products")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.name", "Durian")
        .equals("products.0.stock_age", age(30, 4_000, true))
        .equals("products.1.name", "Mangga")
        .equals("products.1.stock_age", age(7, 5_000, true))
        .equals("products.2.name", "Melon")
        .equals("products.2.stock_age", json!(null))
        .equals("products.3.name", "Nanas")
        .equals("products.3.stock_age", age(30, 3_000, true))
        .equals("products.4.name", "Rambutan")
        .equals("products.4.stock_age", age(30, 4_000, false))
        .equals("products.5.name", "Salak")
        .equals("products.5.stock_age", json!(null));

    Ok(())
}

#[laravel::test]
async fn pemilik_are_reminded_of_fruit_kept_as_long_as_it_stays_fresh(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let apel = fruit("Apel").await?;
    let jeruk = create!(Product::factory() { name: "Jeruk", shelf_life_days: Some(5_u32) }).await?;
    let mangga = create!(Product::factory() { name: "Mangga", shelf_life_days: Some(3_u32) }).await?;
    create!(Product::factory() { name: "Nanas", stock: 2_000, shelf_life_days: Some(10_u32) }).await?;
    let pisang = create!(Product::factory() { name: "Pisang", shelf_life_days: Some(4_u32) }).await?;
    let mut salak = create!(Product::factory() { name: "Salak", shelf_life_days: Some(1_u32) }).await?;

    app.travel_to(store_time(12, 18, 10, 0));
    for product in [&apel, &jeruk, &pisang, &salak] {
        receive(&pemilik, product, 5_000, &budi).await?;
    }
    update!(salak { is_active: false }).await?;
    app.travel_to(store_time(12, 19, 10, 0));
    receive(&pemilik, &mangga, 5_000, &budi).await?;
    app.travel_to(store_time(12, 22, 10, 0));

    // Pisang and Mangga are on their last fresh day, Jeruk has one more, and Apel has no limit.
    // Nanas is older than anything traced.
    for page in ["/", "/reports"] {
        app.get(page)
            .acting_as(&pemilik)
            .await
            .assert_inertia()
            .has_count("aging", 3)
            .equals("aging.0.name", "Nanas")
            .equals("aging.0.stock_age", age(30, 2_000, true))
            .equals("aging.1.name", "Pisang")
            .equals("aging.1.shelf_life_days", 4)
            .equals("aging.1.stock_age", age(4, 5_000, false))
            .equals("aging.2.name", "Mangga")
            .equals("aging.2.stock_age", age(3, 5_000, false));
    }
    app.get("/products")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.name", "Apel")
        .equals("products.0.is_aging", false)
        .equals("products.1.name", "Jeruk")
        .equals("products.1.is_aging", false)
        .equals("products.3.name", "Nanas")
        .equals("products.3.is_aging", true);

    let kasir = User::factory().on_shift().create().await?;
    for page in ["/", "/reports"] {
        app.get(page).acting_as(&kasir).await.assert_inertia().missing("aging");
    }

    Ok(())
}

#[laravel::test]
async fn the_stock_card_shows_how_old_the_stock_is_now(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = create!(Product::factory() { name: "Jeruk", shelf_life_days: Some(7_u32) }).await?;
    let melon = fruit("Melon").await?;

    app.travel_to(store_time(12, 20, 10, 0));
    receive(&pemilik, &jeruk, 5_000, &budi).await?;
    app.travel_to(store_time(12, 22, 10, 0));

    // The card can show an earlier day, but the stock's age is always today's.
    app.get(format!(
        "/products/{}/stock-movements?period=hari&date=2026-12-20",
        jeruk.id
    ))
    .acting_as(&pemilik)
    .await
    .assert_inertia()
    .equals("product.shelf_life_days", 7)
    .equals("stock_age", age(2, 5_000, false));
    app.get(format!("/products/{}/stock-movements", melon.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("stock_age", json!(null));

    Ok(())
}

fn age(days: i64, quantity: i64, is_older: bool) -> serde_json::Value {
    json!({ "days": days, "quantity": quantity, "is_older": is_older })
}

async fn fruit(name: &str) -> laravel::Result<Product> {
    create!(Product::factory() { name }).await
}

async fn receive(user: &User, product: &Product, quantity: u32, supplier: &Supplier) -> laravel::Result<()> {
    const COST_PER_KG: u32 = 10;
    let cost = quantity * COST_PER_KG;

    actions::stock::receive(user, product.id, quantity, cost, 0, supplier, StockPayment::Lunas).await
}

async fn pack(user: &User, paket: &Product, count: u32, fruit: &Product, grams: u32) -> laravel::Result<()> {
    let portion = FruitPortion {
        product_id: fruit.id,
        grams,
    };

    actions::stock::pack(user, paket.id, count, &[portion]).await
}

/// The latest row of `kind` that added stock: the arrival, or the paket of a packing.
async fn latest(kind: MovementKind) -> laravel::Result<StockMovement> {
    StockMovement::query()
        .filter(StockMovement::kind.eq(kind))
        .filter(StockMovement::quantity.gt(0))
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await
}

async fn sell(cashier: &User, shift: &Shift, items: &[(&Product, u32)]) -> laravel::Result<()> {
    const PLENTY_OF_CASH: u32 = 10_000_000;
    let lines: Vec<SaleLine> = items
        .iter()
        .map(|(product, quantity)| SaleLine {
            product_id: product.id,
            quantity: *quantity,
            discount: 0,
        })
        .collect();

    actions::sales::record(
        cashier,
        shift,
        str::uuid(),
        &lines,
        0,
        &Payment {
            method: PaymentMethod::Cash,
            paid_amount: Some(PLENTY_OF_CASH),
            cash_part: None,
            customer_id: None,
        },
    )
    .await?;

    Ok(())
}

fn store_time(month: i8, day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, month, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
