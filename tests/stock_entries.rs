use app::actions;
use app::models::{MovementKind, Product, STORE_TIMEZONE, ShiftKind, StockMovement, StockPayment, Supplier, User};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn the_stock_entry_page_lists_todays_entries(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let rina = User::factory().create().await?;
    let jeruk = create!(Product::factory() { name: "Jeruk Medan" }).await?;

    app.travel_to(store_time(22, 20, 0));
    actions::stock::receive(&kasir, jeruk.id, 1_000, 20_000, 0, &budi, StockPayment::Lunas).await?;
    app.travel_to(store_time(23, 7, 0));
    actions::stock::receive(&rina, jeruk.id, 2_000, 40_000, 0, &budi, StockPayment::Lunas).await?;
    actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    app.travel_to(store_time(23, 9, 0));
    // Only stock that came in is listed.
    actions::stock::discard(&kasir, jeruk.id, 500, "busuk").await?;
    actions::stock::receive(&kasir, jeruk.id, 3_000, 60_000, 5_000, &budi, StockPayment::Tempo).await?;
    let latest = latest_movement().await?;

    // Karyawan see only what they recorded today.
    app.get("/stock-entries/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .has_count("entries", 1)
        .equals("entries.0.id", latest.id)
        .equals("entries.0.product_name", "Jeruk Medan")
        .equals("entries.0.quantity", 3_000)
        .equals("entries.0.cost", 60_000)
        .equals("entries.0.transport_cost", 5_000)
        .equals("entries.0.supplier_name", "Pak Budi")
        .equals("entries.0.on_credit", true)
        .equals("entries.0.user_name", kasir.name.as_str())
        .equals("entries.0.cancelled_at", json!(null));

    // Pemilik see everyone's, newest first.
    app.get("/stock-entries/create")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("entries", 2)
        .equals("entries.0.id", latest.id)
        .equals("entries.1.user_name", rina.name.as_str());

    Ok(())
}

#[laravel::test]
async fn cancelling_a_stock_entry_takes_its_stock_and_average_cost_back(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;
    let apel = Product::factory().create().await?;
    actions::stock::receive(&kasir, jeruk.id, 5_000, 90_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&kasir, jeruk.id, 10_000, 240_000, 0, &budi, StockPayment::Lunas).await?;
    let entry = latest_movement().await?;
    // Other products' stock doesn't hold jeruk's average cost.
    actions::stock::receive(&kasir, apel.id, 1_000, 30_000, 0, &budi, StockPayment::Lunas).await?;
    // (Rp18.000 x 5 kg + Rp240.000) / 15 kg.
    assert_eq!(Product::find_or_fail(jeruk.id).await?.avg_cost, 22_000);

    cancel(&app, &kasir, &entry, "  ").await.assert_invalid(&["reason"]);
    cancel(&app, &kasir, &entry, "Salah timbang, harusnya 1 kg")
        .await
        .assert_redirect_to(format!("/stock-entries/{}", entry.id));

    // Nothing changed the stock since, so the average cost from before the entry comes back.
    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (5_000, 18_000));
    assert_eq!(recorded_stock(&jeruk).await?, jeruk.stock);
    let entry = StockMovement::find_or_fail(entry.id).await?;
    assert!(entry.cancelled_at.is_some());
    assert_eq!(entry.cancelled_by, Some(kasir.id));
    assert_eq!(entry.cancel_reason.as_deref(), Some("Salah timbang, harusnya 1 kg"));
    let taken_back = latest_movement().await?;
    assert_eq!(taken_back.kind, MovementKind::BatalMasuk);
    assert_eq!((taken_back.quantity, taken_back.cost), (-10_000, -240_000));
    assert_eq!(taken_back.user_id, kasir.id);
    assert_eq!(taken_back.note.as_deref(), Some("Salah timbang, harusnya 1 kg"));

    // An entry is cancelled once.
    cancel(&app, &kasir, &entry, "Lagi").await.assert_invalid(&["reason"]);
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 5_000);
    app.get(format!("/stock-entries/{}", entry.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("StockEntries/Show")
        .equals("entry.id", entry.id)
        .equals("cancelling.by", kasir.name.as_str())
        .equals("cancelling.reason", "Salah timbang, harusnya 1 kg")
        .equals("can_cancel", false);

    Ok(())
}

#[laravel::test]
async fn the_average_cost_stays_once_the_stock_changed_after_the_entry(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 90_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 240_000, 0, &budi, StockPayment::Lunas).await?;
    let entry = latest_movement().await?;
    actions::stock::discard(&pemilik, jeruk.id, 12_000, "busuk").await?;

    cancel(&app, &pemilik, &entry, "Salah produk").await.assert_redirect();

    // The average already holds what happened since, so it stays, and the stock may go below zero.
    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (-7_000, 22_000));
    assert_eq!(recorded_stock(&jeruk).await?, jeruk.stock);

    // Entries recorded before cancelling was possible don't know the average before them, so it stays too.
    let mut apel = Product::factory().create().await?;
    let old_entry = create!(StockMovement {
        product_id: apel.id,
        user_id: pemilik.id,
        kind: MovementKind::Masuk,
        quantity: 2_000,
        cost: 50_000,
        supplier_id: budi.id,
        supplier_name: &budi.name,
    })
    .await?;
    update!(apel {
        stock: 2_000,
        avg_cost: 25_000_u32,
    })
    .await?;

    cancel(&app, &pemilik, &old_entry, "Salah produk")
        .await
        .assert_redirect();

    let apel = Product::find_or_fail(apel.id).await?;
    assert_eq!((apel.stock, apel.avg_cost), (0, 25_000));

    Ok(())
}

#[laravel::test]
async fn karyawan_cancel_only_what_they_recorded_during_their_open_shift(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let rina = User::factory().create().await?;
    let jeruk = Product::factory().create().await?;

    app.travel_to(store_time(23, 7, 0));
    actions::stock::receive(&kasir, jeruk.id, 1_000, 20_000, 0, &budi, StockPayment::Lunas).await?;
    let before_shift = latest_movement().await?;
    app.travel_to(store_time(23, 8, 0));
    let mut shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    actions::stock::receive(&rina, jeruk.id, 1_000, 20_000, 0, &budi, StockPayment::Lunas).await?;
    let by_rina = latest_movement().await?;
    app.travel_to(store_time(23, 9, 0));
    actions::stock::receive(&kasir, jeruk.id, 1_000, 20_000, 0, &budi, StockPayment::Lunas).await?;
    let during_shift = latest_movement().await?;

    assert_can_cancel(&app, &kasir, &during_shift, true).await;
    // Karyawan still see what they recorded before this shift, but only pemilik cancel it.
    assert_can_cancel(&app, &kasir, &before_shift, false).await;
    cancel(&app, &kasir, &before_shift, "Salah catat")
        .await
        .assert_forbidden();
    app.get(format!("/stock-entries/{}", by_rina.id))
        .acting_as(&kasir)
        .await
        .assert_forbidden();
    cancel(&app, &kasir, &by_rina, "Salah catat").await.assert_forbidden();

    app.travel_to(store_time(23, 15, 30));
    actions::shifts::close(&mut shift, Some(0)).await?;
    actions::shifts::open(&kasir, ShiftKind::Shift2, 0).await?;

    assert_can_cancel(&app, &kasir, &during_shift, false).await;
    cancel(&app, &kasir, &during_shift, "Salah catat")
        .await
        .assert_forbidden();

    assert_can_cancel(&app, &pemilik, &before_shift, true).await;
    cancel(&app, &pemilik, &during_shift, "Salah catat")
        .await
        .assert_redirect();
    let during_shift = StockMovement::find_or_fail(during_shift.id).await?;
    assert_eq!(during_shift.cancelled_by, Some(pemilik.id));

    Ok(())
}

#[laravel::test]
async fn a_cancelled_entry_on_credit_is_no_longer_owed(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 100_000, 0, &budi, StockPayment::Tempo).await?;
    let entry = latest_movement().await?;
    let payment = actions::supplier_payments::record(&pemilik, None, &budi, 40_000).await?;

    // Part of it is paid, so cancelling it would leave the supplier owing the store.
    cancel(&app, &pemilik, &entry, "Salah catat")
        .await
        .assert_invalid(&["reason"]);
    assert_eq!(budi.debt().await?, 60_000);
    assert!(StockMovement::find_or_fail(entry.id).await?.cancelled_at.is_none());

    actions::supplier_payments::cancel(&pemilik, &payment, "Uangnya dikembalikan").await?;
    cancel(&app, &pemilik, &entry, "Salah catat").await.assert_redirect();

    assert_eq!(budi.debt().await?, 0);
    assert!(budi.unpaid_stock_in().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn only_stock_entries_are_shown_and_cancelled_here(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 1_000, 20_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::discard(&pemilik, jeruk.id, 500, "busuk").await?;
    let loss = latest_movement().await?;

    app.get(format!("/stock-entries/{}", loss.id))
        .acting_as(&pemilik)
        .await
        .assert_not_found();
    cancel(&app, &pemilik, &loss, "Salah catat").await.assert_not_found();

    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 500);
    assert!(StockMovement::find_or_fail(loss.id).await?.cancelled_at.is_none());

    Ok(())
}

async fn cancel(app: &Application, user: &User, entry: &StockMovement, reason: &str) -> TestResponse {
    app.post(format!("/stock-entries/{}/cancellations", entry.id))
        .acting_as(user)
        .json(json!({ "reason": reason }))
        .await
}

async fn assert_can_cancel(app: &Application, user: &User, entry: &StockMovement, can_cancel: bool) {
    app.get(format!("/stock-entries/{}", entry.id))
        .acting_as(user)
        .await
        .assert_inertia()
        .equals("can_cancel", can_cancel);
}

async fn latest_movement() -> laravel::Result<StockMovement> {
    StockMovement::query()
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await
}

/// Stock is the sum of every change to it.
async fn recorded_stock(product: &Product) -> laravel::Result<i64> {
    let recorded: Option<i64> = StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .sum(StockMovement::quantity)
        .await?;

    Ok(recorded.unwrap_or_default())
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
