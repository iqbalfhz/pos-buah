use app::actions;
use app::actions::sales::{Payment, SaleLine};
use app::models::{
    PaymentMethod, Product, STORE_TIMEZONE, Sale, Shift, ShiftKind, StockMovement, StockPayment, Supplier, User,
};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

#[laravel::test]
async fn pemilik_see_what_fruit_to_buy_from_the_supplier_it_last_came_from(app: Application) -> laravel::Result<()> {
    // Added before Bu Ani, to show the groups go by name.
    let budi = create!(Supplier::factory() {
        name: "Pak Budi",
        phone: "0812 1111 2222",
    })
    .await?;
    let ani = create!(Supplier::factory() { name: "Bu Ani" }).await?;
    let mut lama = create!(Supplier::factory() { name: "Pak Lama" }).await?;
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let jeruk = create!(Product::factory() { name: "Jeruk Medan" }).await?;
    let mangga = create!(Product::factory() { name: "Mangga" }).await?;
    let apel = create!(Product::factory() { name: "Apel" }).await?;
    let salak = create!(Product::factory() { name: "Salak" }).await?;
    let melon = create!(Product::factory() { name: "Melon" }).await?;
    let pisang = create!(Product::factory() { name: "Pisang", stock: 10_000 }).await?;
    let pepaya = create!(Product::factory() { name: "Pepaya", stock: 9_000 }).await?;
    let kiwi = create!(Product::factory() { name: "Kiwi", stock: 3_501 }).await?;
    create!(Product::factory() { name: "Anggur" }).await?;
    let parsel = create!(Product::factory().paket() { name: "Parsel" }).await?;
    let mut nanas = create!(Product::factory() { name: "Nanas", stock: 1_000 }).await?;

    for (product, quantity, supplier) in [
        (&jeruk, 5_000, &budi),
        (&jeruk, 2_000, &ani),
        (&mangga, 3_000, &budi),
        (&apel, 1_000, &budi),
        (&apel, 4_000, &ani),
        (&salak, 1_000, &lama),
    ] {
        actions::stock::receive(&pemilik, product.id, quantity, 10_000, 0, supplier, StockPayment::Lunas).await?;
    }
    actions::stock::cancel_entry(&pemilik, &latest_stock_entry_of(&apel).await?, "Salah produk").await?;
    update!(lama { is_active: false }).await?;
    let sold = [
        (&jeruk, 7_000),
        (&mangga, 2_800),
        (&apel, 1_000),
        (&salak, 1_000),
        (&melon, 1_500),
        (&pisang, 1_000),
        (&pepaya, 7_000),
        (&kiwi, 3_501),
        (&parsel, 1),
        (&nanas, 1_000),
    ];
    sell(&pemilik, &shift, &sold).await?;
    update!(nanas { is_active: false }).await?;
    app.travel_to(store_time(22, 10, 0));

    // Enough for 2 days by default. Jeruk used 1 kg a day and is gone, so 2 kg. Mangga used 400 g a day
    // and has 200 g left, so 600 g, rounded up to 1 kg. Kiwi needs just over 1 kg, so 2 kg. Melon is
    // below zero, which counts as none left. Pepaya has exactly enough, so it isn't listed.
    app.get("/shopping-list")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("days", 2)
        .has_count("groups", 3)
        .equals("groups.0.supplier.name", "Bu Ani")
        .has_count("groups.0.items", 1)
        .equals("groups.0.items.0.name", "Jeruk Medan")
        .equals("groups.0.items.0.kilograms", 2)
        .equals("groups.1.supplier.name", "Pak Budi")
        .equals("groups.1.supplier.phone", "0812 1111 2222")
        .has_count("groups.1.items", 2)
        .equals("groups.1.items.0.name", "Apel")
        .equals("groups.1.items.0.kilograms", 1)
        .equals("groups.1.items.1.name", "Mangga")
        .equals("groups.1.items.1.stock", 200)
        .equals("groups.1.items.1.used_last_week", 2_800)
        .equals("groups.1.items.1.kilograms", 1)
        .equals("groups.2.supplier", Value::Null)
        .has_count("groups.2.items", 3)
        .equals("groups.2.items.0.name", "Kiwi")
        .equals("groups.2.items.0.kilograms", 2)
        .equals("groups.2.items.1.name", "Melon")
        .equals("groups.2.items.1.kilograms", 1)
        .equals("groups.2.items.2.name", "Salak");

    let kasir = User::factory().on_shift().create().await?;
    app.get("/shopping-list").acting_as(&kasir).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_shopping_list_lasts_the_days_pemilik_pick(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let jeruk = create!(Product::factory() { stock: 7_200 }).await?;
    sell(&pemilik, &shift, &[(&jeruk, 7_000)]).await?;
    app.travel_to(store_time(22, 10, 0));

    // 1 kg a day, less the 200 g left. A number of days outside 1 to 7 falls back to 2.
    for (query, days, kilograms) in [
        ("days=1", 1, 1),
        ("days=3", 3, 3),
        ("days=7", 7, 7),
        ("days=8", 2, 2),
        ("days=0", 2, 2),
    ] {
        app.get(format!("/shopping-list?{query}"))
            .acting_as(&pemilik)
            .await
            .assert_inertia()
            .equals("days", days)
            .equals("groups.0.items.0.kilograms", kilograms);
    }

    Ok(())
}

async fn latest_stock_entry_of(product: &Product) -> laravel::Result<StockMovement> {
    StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await
}

async fn sell(cashier: &User, shift: &Shift, items: &[(&Product, u32)]) -> laravel::Result<Sale> {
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
    .await
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
