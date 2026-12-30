use app::actions;
use app::models::{OfflinePass, Product, STORE_TIMEZONE, Sale, Shift, ShiftKind, User};
use laravel::model::create;
use laravel::str;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

#[laravel::test]
async fn a_shift_run_offline_arrives_with_its_sales(app: Application) -> laravel::Result<()> {
    let morning = User::factory().create().await?;
    let evening = User::factory().create().await?;
    app.travel_to(store_time(8, 0));
    let shift_1 = actions::shifts::open(&morning, ShiftKind::Shift1, 500_000).await?;

    // The connection drops, and the morning cashier leaves without counting the drawer...
    let mut shift_2 = offline_shift(&evening, "shift_2", store_time(15, 5))?;
    shift_2["closed_at"] = json!(store_time(22, 30).timestamp());
    shift_2["counted_cash"] = json!(324_000);
    app.travel_to(store_time(23, 0));
    send(&app, &morning, &shift_2).await.assert_no_content();
    let sale = offline_sale(&evening, &shift_2, store_time(16, 0)).await?;
    app.post("/offline-sales")
        .acting_as(&morning)
        .json(sale)
        .await
        .assert_no_content();

    let shift_1 = Shift::find_or_fail(shift_1.id).await?;
    assert_eq!(shift_1.closed_at, Some(store_time(15, 5).timestamp()));
    assert!(shift_1.is_uncounted()?);
    assert!(!shift_1.is_offline);

    let shift_2 = latest_shift_of(&evening).await?;
    assert_eq!(shift_2.opened_at, store_time(15, 5).timestamp());
    assert_eq!(shift_2.cash_difference(shift_2.expected_cash().await?), Some(-500));
    assert_eq!(shift_2.overtime_minutes()?, Some(30));
    assert!(shift_2.is_offline);
    let sale = Sale::query().first_or_fail().await?;
    assert_eq!((sale.shift_id, sale.needs_review), (shift_2.id, false));

    Ok(())
}

#[laravel::test]
async fn counting_offline_completes_a_shift_the_server_already_ended(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    app.travel_to(store_time(8, 0));
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 500_000).await?;
    let mut counted = offline_shift(&kasir, "shift_1", store_time(8, 0))?;
    counted["uuid"] = json!(shift.uuid);
    counted["closed_at"] = json!(store_time(14, 50).timestamp());
    counted["counted_cash"] = json!(510_000);

    app.travel_to(store_time(15, 10));
    app.get("/").acting_as(&kasir).await.assert_redirect_to("/login");
    send(&app, &kasir, &counted).await.assert_no_content();

    let shift = Shift::find_or_fail(shift.id).await?;
    assert_eq!(shift.closed_at, Some(store_time(14, 50).timestamp()));
    assert_eq!(shift.counted_cash, Some(510_000));
    assert!(shift.is_offline);

    // A count that's already in is never replaced...
    counted["counted_cash"] = json!(0);
    send(&app, &kasir, &counted).await.assert_no_content();
    assert_eq!(Shift::find_or_fail(shift.id).await?.counted_cash, Some(510_000));

    Ok(())
}

#[laravel::test]
async fn an_offline_count_of_notes_and_coins_adds_up_on_the_server(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    app.travel_to(store_time(8, 0));
    let mut counted = offline_shift(&kasir, "shift_1", store_time(8, 0))?;
    counted["closed_at"] = json!(store_time(14, 50).timestamp());
    app.travel_to(store_time(15, 10));

    counted["cash_count"] = json!({ "7000": 1 });
    send(&app, &kasir, &counted).await.assert_invalid(&["cash_count"]);
    counted["cash_count"] = json!({ "100000": 10_001 });
    send(&app, &kasir, &counted)
        .await
        .assert_invalid(&["cash_count.100000"]);
    assert_eq!(Shift::query().count().await?, 0);

    counted["cash_count"] = json!({ "100000": 3, "5000": 1, "200": 2 });
    send(&app, &kasir, &counted).await.assert_no_content();
    let shift = Shift::query().first_or_fail().await?;
    assert_eq!(shift.counted_cash, Some(305_400));
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("shown_shift.cash_count", json!({ "100000": 3, "5000": 1, "200": 2 }));

    Ok(())
}

#[laravel::test]
async fn sending_the_same_shift_twice_opens_it_once(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    app.travel_to(store_time(16, 0));
    let shift = offline_shift(&kasir, "shift_2", store_time(15, 5))?;

    send(&app, &kasir, &shift).await.assert_no_content();
    send(&app, &kasir, &shift).await.assert_no_content();

    assert_eq!(Shift::query().count().await?, 1);
    let shift = Shift::open_for(&kasir).await?.expect("the shift should still run");
    assert_eq!(shift.opening_cash, 300_000);

    Ok(())
}

#[laravel::test]
async fn a_shift_opened_since_then_ends_the_one_that_arrives_late(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    app.travel_to(store_time(17, 0));
    let online = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;

    let late = offline_shift(&kasir, "shift_2", store_time(15, 5))?;
    send(&app, &pemilik, &late).await.assert_no_content();

    assert_eq!(
        latest_shift_of(&kasir).await?.closed_at,
        Some(store_time(17, 0).timestamp())
    );
    assert!(Shift::find_or_fail(online.id).await?.closed_at.is_none());

    Ok(())
}

/// Otherwise a PC clock running ahead ends shifts that are still open, and adds overtime nobody worked.
#[laravel::test]
async fn a_shift_never_reaches_into_the_future(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    app.travel_to(store_time(16, 0));
    actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let mut shift = offline_shift(&kasir, "shift_2", store_time(21, 0))?;
    shift["closed_at"] = json!(store_time(23, 0).timestamp());
    shift["counted_cash"] = json!(300_000);

    send(&app, &kasir, &shift).await.assert_no_content();

    let now = store_time(16, 0).timestamp();
    assert_eq!(latest_shift_of(&pemilik).await?.closed_at, Some(now));
    let shift = latest_shift_of(&kasir).await?;
    assert_eq!((shift.opened_at, shift.closed_at), (now, Some(now)));

    Ok(())
}

/// Their times come from the PC's clock and decide the karyawan's wages. Pemilik aren't paid wages.
#[laravel::test]
async fn karyawan_shifts_opened_or_closed_offline_wait_for_pemilik(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    app.travel_to(store_time(8, 0));
    let online = actions::shifts::open(&kasir, ShiftKind::Shift1, 500_000).await?;
    let mut closed_offline = offline_shift(&kasir, "shift_1", store_time(8, 0))?;
    closed_offline["uuid"] = json!(online.uuid);
    closed_offline["closed_at"] = json!(store_time(14, 50).timestamp());
    closed_offline["counted_cash"] = json!(500_000);
    let opened_offline = offline_shift(&kasir, "shift_2", store_time(15, 5))?;
    let reguler = offline_shift(&pemilik, "reguler", store_time(16, 0))?;

    app.travel_to(store_time(17, 0));
    send(&app, &kasir, &closed_offline).await.assert_no_content();
    send(&app, &kasir, &opened_offline).await.assert_no_content();
    send(&app, &pemilik, &reguler).await.assert_no_content();

    assert!(Shift::find_or_fail(online.id).await?.needs_review);
    assert!(latest_shift_of(&kasir).await?.needs_review);
    assert!(!latest_shift_of(&pemilik).await?.needs_review);

    Ok(())
}

/// Otherwise a count sent hours later adds overtime after someone else took over the drawer.
#[laravel::test]
async fn a_late_count_keeps_the_time_the_server_ended_the_shift(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    app.travel_to(store_time(15, 0));
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift2, 300_000).await?;
    app.travel_to(store_time(21, 0));
    actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;

    let mut counted = offline_shift(&kasir, "shift_2", store_time(15, 0))?;
    counted["uuid"] = json!(shift.uuid);
    counted["closed_at"] = json!(store_time(23, 30).timestamp());
    counted["counted_cash"] = json!(300_000);
    app.travel_to(store_time(23, 45));
    send(&app, &kasir, &counted).await.assert_no_content();

    let shift = Shift::find_or_fail(shift.id).await?;
    assert_eq!(shift.closed_at, Some(store_time(21, 0).timestamp()));
    assert_eq!(shift.counted_cash, Some(300_000));
    assert_eq!(shift.overtime_minutes()?, Some(0));

    Ok(())
}

/// A PC clock set back while the shift ran can't close it before it opened.
#[laravel::test]
async fn a_shift_never_closes_before_it_opened(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    app.travel_to(store_time(22, 0));
    let mut shift = offline_shift(&kasir, "shift_2", store_time(21, 0))?;
    shift["closed_at"] = json!(store_time(20, 0).timestamp());
    shift["counted_cash"] = json!(300_000);

    send(&app, &kasir, &shift).await.assert_no_content();

    let shift = latest_shift_of(&kasir).await?;
    assert_eq!(shift.closed_at, Some(store_time(21, 0).timestamp()));

    Ok(())
}

#[laravel::test]
async fn offline_shifts_follow_the_same_rules(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    app.travel_to(store_time(20, 0));
    let shift_2 = offline_shift(&kasir, "shift_2", store_time(15, 0))?;

    app.post("/offline-shifts")
        .json(shift_2.clone())
        .await
        .assert_unauthorized();
    let mut forged = shift_2.clone();
    forged["offline_pass"] = json!("1");
    send(&app, &kasir, &forged).await.assert_invalid(&["offline_pass"]);

    for (kind, opened_at) in [
        ("reguler", store_time(9, 0)),
        ("shift_2", store_time(14, 59)),
        ("shift_1", store_time(15, 0)),
    ] {
        let shift = offline_shift(&kasir, kind, opened_at)?;
        send(&app, &kasir, &shift).await.assert_invalid(&["kind"]);
    }
    assert_eq!(Shift::query().count().await?, 0);

    send(&app, &kasir, &shift_2).await.assert_no_content();
    let mut stolen = shift_2;
    stolen["offline_pass"] = json!(OfflinePass::issue(&pemilik)?);
    send(&app, &pemilik, &stolen).await.assert_invalid(&["uuid"]);

    let reguler = offline_shift(&pemilik, "reguler", store_time(16, 0))?;
    send(&app, &pemilik, &reguler).await.assert_no_content();

    Ok(())
}

async fn send(app: &Application, user: &User, shift: &Value) -> TestResponse {
    app.post("/offline-shifts").acting_as(user).json(shift.clone()).await
}

/// A running shift with Rp300.000 in the drawer, as the browser keeps it.
fn offline_shift(cashier: &User, kind: &str, opened_at: ZonedDateTime) -> laravel::Result<Value> {
    Ok(json!({
        "uuid": str::uuid(),
        "offline_pass": OfflinePass::issue(cashier)?,
        "kind": kind,
        "opening_cash": 300_000,
        "opened_at": opened_at.timestamp(),
        "closed_at": null,
        "counted_cash": null,
    }))
}

/// 1,25 kg of jeruk paid in cash, Rp24.500 after rounding.
async fn offline_sale(cashier: &User, shift: &Value, sold_at: ZonedDateTime) -> laravel::Result<Value> {
    let jeruk = create!(Product::factory() { price: 19_500_u32 }).await?;

    Ok(json!({
        "uuid": str::uuid(),
        "offline_pass": OfflinePass::issue(cashier)?,
        "shift_uuid": shift["uuid"],
        "sequence": 1,
        "created_at": sold_at.timestamp(),
        "payment_method": "cash",
        "paid_amount": 24_500,
        "total": 24_500,
        "items": [{ "product_id": jeruk.id, "price": 19_500, "quantity": 1_250 }],
    }))
}

fn store_time(hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, 21)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}

async fn latest_shift_of(user: &User) -> laravel::Result<Shift> {
    Shift::query()
        .filter(Shift::user_id.eq(user.id))
        .latest(Shift::opened_at)
        .first_or_fail()
        .await
}
