use app::actions;
use app::actions::sales::{Payment, SaleLine};
use app::actions::stock::StockCount;
use app::models::{
    PaymentMethod, Product, STORE_TIMEZONE, Sale, Shift, ShiftKind, StockMovement, StockPayment, Supplier, User,
};
use laravel::model::create;
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ZonedDateTime, civil};
use serde_json::Value;

#[laravel::test]
async fn a_stock_card_shows_each_change_between_the_days_opening_and_closing_stock(
    app: Application,
) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let ani = create!(Supplier::factory() { name: "Bu Ani" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    let apel = Product::factory().create().await?;

    app.travel_to(store_time(21, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;

    app.travel_to(store_time(22, 7, 0));
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 75_000, 0, &ani, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, apel.id, 3_000, 90_000, 0, &ani, StockPayment::Lunas).await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 500_000).await?;
    app.travel_to(store_time(22, 10, 0));
    sell(&kasir, &shift, &[(&jeruk, 1_000)]).await?;
    app.travel_to(store_time(22, 10, 30));
    // Two lines of the same fruit are still one transaction.
    sell(&kasir, &shift, &[(&jeruk, 500), (&apel, 400), (&jeruk, 250)]).await?;
    app.travel_to(store_time(22, 11, 0));
    actions::stock::discard(&pemilik, jeruk.id, 200, "busuk").await?;
    app.travel_to(store_time(22, 12, 0));
    let mistake = sell(&kasir, &shift, &[(&jeruk, 300)]).await?;
    actions::sales::void(&kasir, &mistake, "Salah timbang").await?;
    app.travel_to(store_time(22, 17, 0));
    count(&pemilik, &jeruk, 13_050, 13_000).await?;

    app.travel_to(store_time(23, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 2_000, 30_000, 0, &budi, StockPayment::Lunas).await?;

    let kasir_name = kasir.name.as_str();
    app.get(format!(
        "/products/{}/stock-movements?period=hari&date=2026-12-22",
        jeruk.id
    ))
    .acting_as(&pemilik)
    .await
    .assert_inertia()
    .component("Products/StockMovements/Index")
    .equals("product.name", jeruk.name.as_str())
    .equals("days.first", "2026-12-22")
    .equals("card.opening", 10_000)
    .satisfies("card.lines", |lines: Vec<Value>| {
        assert_eq!(
            without_times_or_links(lines),
            [
                line("masuk", 5_000, 15_000, None, Some(&pemilik.name), Some("Bu Ani"), None),
                line("terjual", -1_750, 13_250, Some(2), Some(kasir_name), None, None),
                line("terbuang", -200, 13_050, None, Some(&pemilik.name), None, Some("busuk")),
                line("terjual", -300, 12_750, Some(1), Some(kasir_name), None, None),
                line(
                    "batal",
                    300,
                    13_050,
                    Some(1),
                    Some(kasir_name),
                    None,
                    Some("Salah timbang")
                ),
                line("opname", -50, 13_000, None, Some(&pemilik.name), None, None),
            ]
        );
        true
    })
    .satisfies("card.lines.1.first_at", |time: Timestamp| {
        time < store_time(22, 10, 30).timestamp()
    })
    .satisfies("card.lines.1.last_at", |time: Timestamp| {
        time >= store_time(22, 10, 30).timestamp()
    })
    .equals("card.closing", 13_000);

    Ok(())
}

#[laravel::test]
async fn a_weeks_stock_card_adds_up_sales_one_day_at_a_time(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let ani = create!(Supplier::factory() { name: "Bu Ani" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let jeruk = Product::factory().create().await?;

    // The week runs from Monday 21 to Sunday 27 December.
    app.travel_to(store_time(20, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    app.travel_to(store_time(21, 9, 0));
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 500_000).await?;
    let monday = sell(&kasir, &shift, &[(&jeruk, 1_000)]).await?;
    app.travel_to(store_time(22, 9, 0));
    let tuesday = sell(&kasir, &shift, &[(&jeruk, 500)]).await?;
    // Voids by different people with different reasons keep neither name nor reason.
    actions::sales::void(&kasir, &tuesday, "Salah timbang").await?;
    actions::sales::void(&pemilik, &monday, "Pembeli batal").await?;
    // Only sales and voids add up: two stock entries in a row stay two lines.
    app.travel_to(store_time(23, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 2_000, 30_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, jeruk.id, 1_000, 15_000, 0, &ani, StockPayment::Lunas).await?;

    app.get(format!(
        "/products/{}/stock-movements?period=minggu&date=2026-12-24",
        jeruk.id
    ))
    .acting_as(&pemilik)
    .await
    .assert_inertia()
    .equals("period", "minggu")
    .equals("days.first", "2026-12-21")
    .equals("days.last", "2026-12-27")
    .equals("card.opening", 10_000)
    .satisfies("card.lines", |lines: Vec<Value>| {
        assert_eq!(
            without_times_or_links(lines),
            [
                line("terjual", -1_000, 9_000, Some(1), Some(&kasir.name), None, None),
                line("terjual", -500, 8_500, Some(1), Some(&kasir.name), None, None),
                line("batal", 1_500, 10_000, Some(2), None, None, None),
                line(
                    "masuk",
                    2_000,
                    12_000,
                    None,
                    Some(&pemilik.name),
                    Some("Pak Budi"),
                    None
                ),
                line("masuk", 1_000, 13_000, None, Some(&pemilik.name), Some("Bu Ani"), None),
            ]
        );
        true
    })
    .equals("card.closing", 13_000);

    Ok(())
}

#[laravel::test]
async fn a_day_without_changes_keeps_its_stock(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    app.travel_to(store_time(20, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;

    app.get(format!("/products/{}/stock-movements?date=2026-12-22", jeruk.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("period", "hari")
        .equals("card.opening", 10_000)
        .has_count("card.lines", 0)
        .equals("card.closing", 10_000);

    Ok(())
}

#[laravel::test]
async fn a_cancelled_stock_entry_shows_on_the_stock_card(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    app.travel_to(store_time(22, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 75_000, 0, &budi, StockPayment::Lunas).await?;
    let entry = StockMovement::query().first_or_fail().await?;
    app.travel_to(store_time(22, 9, 30));
    actions::stock::cancel_entry(&pemilik, &entry, "Salah produk").await?;

    app.get(format!(
        "/products/{}/stock-movements?period=hari&date=2026-12-22",
        jeruk.id
    ))
    .acting_as(&pemilik)
    .await
    .assert_inertia()
    .satisfies("card.lines", |lines: Vec<Value>| {
        assert_eq!(
            without_times_or_links(lines),
            [
                line("masuk", 5_000, 5_000, None, Some(&pemilik.name), Some("Pak Budi"), None),
                line(
                    "batal_masuk",
                    -5_000,
                    0,
                    None,
                    Some(&pemilik.name),
                    None,
                    Some("Salah produk")
                ),
            ]
        );
        true
    })
    // Each stock entry links to the page that cancels it.
    .equals("card.lines.0.stock_entry_id", entry.id)
    .equals("card.lines.1.stock_entry_id", json!(null))
    .equals("card.closing", 0);

    Ok(())
}

#[laravel::test]
async fn returns_to_suppliers_show_on_the_stock_card(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    app.travel_to(store_time(22, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 75_000, 0, &budi, StockPayment::Lunas).await?;
    let entry = StockMovement::query().first_or_fail().await?;
    app.travel_to(store_time(22, 9, 30));
    let returned = actions::stock::return_to_supplier(&pemilik, &entry, 1_000, "Busuk", Some(false)).await?;
    actions::stock::cancel_supplier_return(&pemilik, &returned, "Masih bagus").await?;

    app.get(format!(
        "/products/{}/stock-movements?period=hari&date=2026-12-22",
        jeruk.id
    ))
    .acting_as(&pemilik)
    .await
    .assert_inertia()
    .satisfies("card.lines", |lines: Vec<Value>| {
        assert_eq!(
            without_times_or_links(lines),
            [
                line("masuk", 5_000, 5_000, None, Some(&pemilik.name), Some("Pak Budi"), None),
                line(
                    "retur_pemasok",
                    -1_000,
                    4_000,
                    None,
                    Some(&pemilik.name),
                    Some("Pak Budi"),
                    Some("Busuk")
                ),
                line(
                    "batal_retur_pemasok",
                    1_000,
                    5_000,
                    None,
                    Some(&pemilik.name),
                    None,
                    Some("Masih bagus")
                ),
            ]
        );
        true
    })
    // A return links to the stock entry it came from, where pemilik cancel it.
    .equals("card.lines.1.stock_entry_id", entry.id)
    .equals("card.lines.2.stock_entry_id", json!(null));

    Ok(())
}

#[laravel::test]
async fn karyawan_cannot_see_stock_cards(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;

    app.get(format!("/products/{}/stock-movements", jeruk.id))
        .acting_as(&karyawan)
        .await
        .assert_forbidden();

    Ok(())
}

/// Leaves out when each line happened and the stock entry it links to, which the tests check on their own.
fn without_times_or_links(lines: Vec<Value>) -> Vec<Value> {
    lines
        .into_iter()
        .map(|mut line| {
            if let Some(fields) = line.as_object_mut() {
                fields.remove("first_at");
                fields.remove("last_at");
                fields.remove("stock_entry_id");
            }
            line
        })
        .collect()
}

/// A stock card line as the page receives it, without its times.
fn line(
    kind: &str,
    quantity: i64,
    balance: i64,
    transactions: Option<u32>,
    user_name: Option<&str>,
    supplier_name: Option<&str>,
    note: Option<&str>,
) -> Value {
    json!({
        "kind": kind,
        "quantity": quantity,
        "balance": balance,
        "transactions": transactions,
        "user_name": user_name,
        "supplier_name": supplier_name,
        "note": note,
    })
}

async fn count(user: &User, product: &Product, recorded: i64, counted: u32) -> laravel::Result<()> {
    let counts = [StockCount {
        product_id: product.id,
        recorded,
        counted,
    }];
    actions::stock::count(user, &counts).await?;

    Ok(())
}

async fn sell(cashier: &User, shift: &Shift, items: &[(&Product, u32)]) -> laravel::Result<Sale> {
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
            method: PaymentMethod::Qris,
            paid_amount: None,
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
