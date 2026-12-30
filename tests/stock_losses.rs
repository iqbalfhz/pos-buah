use app::actions;
use app::actions::stock::StockCount;
use app::models::{MovementKind, Product, STORE_TIMEZONE, ShiftKind, StockMovement, StockPayment, Supplier, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn the_stock_loss_page_lists_todays_discards(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let rina = User::factory().create().await?;
    let jeruk = fruit_in_stock().await?;

    app.travel_to(store_time(22, 20, 0));
    actions::stock::discard(&kasir, jeruk.id, 100, "busuk").await?;
    app.travel_to(store_time(23, 7, 0));
    actions::stock::discard(&rina, jeruk.id, 200, "rusak").await?;
    actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    app.travel_to(store_time(23, 9, 0));
    // Only fruit thrown away is listed.
    actions::stock::receive(&kasir, jeruk.id, 1_000, 20_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::discard(&kasir, jeruk.id, 500, "susut").await?;
    let latest = latest_movement().await?;

    // Karyawan see only what they recorded today.
    app.get("/stock-losses/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .has_count("losses", 1)
        .equals("losses.0.id", latest.id)
        .equals("losses.0.product_name", jeruk.name.as_str())
        .equals("losses.0.quantity", -500)
        .equals("losses.0.cost", latest.cost)
        .equals("losses.0.reason", "susut")
        .equals("losses.0.user_name", kasir.name.as_str())
        .equals("losses.0.cancelled_at", json!(null));

    // Pemilik see everyone's, newest first.
    app.get("/stock-losses/create")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("losses", 2)
        .equals("losses.0.id", latest.id)
        .equals("losses.1.user_name", rina.name.as_str());

    Ok(())
}

#[laravel::test]
async fn cancelling_a_discard_puts_the_fruit_back(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = fruit_in_stock().await?;
    actions::stock::discard(&kasir, jeruk.id, 1_000, "busuk").await?;
    let loss = latest_movement().await?;
    assert_eq!(loss.cost, -18_000);

    cancel(&app, &kasir, &loss, "  ")
        .await
        .assert_invalid_messages(&[("reason", "Tulis alasan pembatalan.")]);
    cancel(&app, &kasir, &loss, "Salah produk, harusnya mangga")
        .await
        .assert_redirect_to(format!("/stock-losses/{}", loss.id));

    // Throwing fruit away leaves the average cost alone, and so does putting it back.
    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (6_000, 18_000));
    let loss = StockMovement::find_or_fail(loss.id).await?;
    assert!(loss.cancelled_at.is_some());
    assert_eq!(loss.cancelled_by, Some(kasir.id));
    assert_eq!(loss.cancel_reason.as_deref(), Some("Salah produk, harusnya mangga"));
    let put_back = latest_movement().await?;
    assert_eq!(put_back.kind, MovementKind::BatalTerbuang);
    assert_eq!((put_back.quantity, put_back.cost), (1_000, 18_000));
    assert_eq!(put_back.user_id, kasir.id);
    assert_eq!(put_back.note.as_deref(), Some("Salah produk, harusnya mangga"));

    // A discard is cancelled once.
    cancel(&app, &kasir, &loss, "Lagi")
        .await
        .assert_invalid_messages(&[("reason", "sudah dibatalkan")]);
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 6_000);
    app.get(format!("/stock-losses/{}", loss.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("StockLosses/Show")
        .equals("loss.id", loss.id)
        .equals("loss.reason", "busuk")
        .equals("cancelling.by", kasir.name.as_str())
        .equals("cancelling.reason", "Salah produk, harusnya mangga")
        .equals("can_cancel", false);

    Ok(())
}

#[laravel::test]
async fn karyawan_cancel_only_what_they_recorded_during_their_open_shift(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let rina = User::factory().create().await?;
    let jeruk = fruit_in_stock().await?;

    app.travel_to(store_time(23, 7, 0));
    actions::stock::discard(&kasir, jeruk.id, 100, "busuk").await?;
    let before_shift = latest_movement().await?;
    app.travel_to(store_time(23, 8, 0));
    let mut shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    actions::stock::discard(&rina, jeruk.id, 100, "busuk").await?;
    let by_rina = latest_movement().await?;
    app.travel_to(store_time(23, 9, 0));
    actions::stock::discard(&kasir, jeruk.id, 100, "busuk").await?;
    let during_shift = latest_movement().await?;

    assert_can_cancel(&app, &kasir, &during_shift, true).await;
    // Karyawan still see what they recorded before this shift, but only pemilik cancel it.
    assert_can_cancel(&app, &kasir, &before_shift, false).await;
    cancel(&app, &kasir, &before_shift, "Salah catat")
        .await
        .assert_forbidden();
    app.get(format!("/stock-losses/{}", by_rina.id))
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
    // Whoever cancels records the row that puts the fruit back.
    assert_eq!(latest_movement().await?.user_id, pemilik.id);

    Ok(())
}

#[laravel::test]
async fn only_todays_discards_can_be_cancelled(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = fruit_in_stock().await?;
    app.travel_to(store_time(23, 23, 50));
    actions::stock::discard(&pemilik, jeruk.id, 1_000, "busuk").await?;
    let loss = latest_movement().await?;

    assert_can_cancel(&app, &pemilik, &loss, true).await;

    // A new store day began at midnight WIB, and a past day's report stays as it is.
    app.travel_to(store_time(24, 0, 10));
    assert_can_cancel(&app, &pemilik, &loss, false).await;
    cancel(&app, &pemilik, &loss, "Salah catat").await.assert_forbidden();
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 5_000);

    Ok(())
}

#[laravel::test]
async fn a_stock_count_after_the_discard_keeps_it(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = fruit_in_stock().await?;
    let apel = fruit_in_stock().await?;
    count(&pemilik, &jeruk, 5_900).await?;
    actions::stock::discard(&pemilik, jeruk.id, 1_000, "busuk").await?;
    let before_count = latest_movement().await?;
    // Only a later count of the same product matters, and other changes don't.
    count(&pemilik, &apel, 5_900).await?;
    actions::stock::discard(&pemilik, jeruk.id, 200, "rusak").await?;

    cancel(&app, &pemilik, &before_count, "Salah catat")
        .await
        .assert_redirect();
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 5_700);

    actions::stock::discard(&pemilik, jeruk.id, 300, "busuk").await?;
    let counted_after = latest_movement().await?;
    count(&pemilik, &jeruk, 5_000).await?;

    // The count already set the stock to what was weighed.
    cancel(&app, &pemilik, &counted_after, "Salah catat")
        .await
        .assert_invalid_messages(&[("reason", "stok opname")]);
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 5_000);
    let counted_after = StockMovement::find_or_fail(counted_after.id).await?;
    assert!(counted_after.cancelled_at.is_none());

    Ok(())
}

#[laravel::test]
async fn only_discards_are_shown_and_cancelled_here(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = fruit_in_stock().await?;
    actions::stock::receive(&pemilik, jeruk.id, 1_000, 18_000, 0, &budi, StockPayment::Lunas).await?;
    let entry = latest_movement().await?;

    app.get(format!("/stock-losses/{}", entry.id))
        .acting_as(&pemilik)
        .await
        .assert_not_found();
    cancel(&app, &pemilik, &entry, "Salah catat").await.assert_not_found();

    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 7_000);
    assert!(StockMovement::find_or_fail(entry.id).await?.cancelled_at.is_none());

    Ok(())
}

async fn cancel(app: &Application, user: &User, loss: &StockMovement, reason: &str) -> TestResponse {
    app.post(format!("/stock-losses/{}/cancellations", loss.id))
        .acting_as(user)
        .json(json!({ "reason": reason }))
        .await
}

async fn assert_can_cancel(app: &Application, user: &User, loss: &StockMovement, can_cancel: bool) {
    app.get(format!("/stock-losses/{}", loss.id))
        .acting_as(user)
        .await
        .assert_inertia()
        .equals("can_cancel", can_cancel);
}

/// Weighs `product` as `counted`, against the stock it has now.
async fn count(user: &User, product: &Product, counted: u32) -> laravel::Result<()> {
    let recorded = Product::find_or_fail(product.id).await?.stock;
    let weighed = StockCount {
        product_id: product.id,
        recorded,
        counted,
    };
    actions::stock::count(user, &[weighed]).await?;

    Ok(())
}

/// 6 kg at Rp18.000 per kg.
async fn fruit_in_stock() -> laravel::Result<Product> {
    create!(Product::factory() {
        stock: 6_000,
        avg_cost: 18_000_u32,
    })
    .await
}

async fn latest_movement() -> laravel::Result<StockMovement> {
    StockMovement::query()
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
