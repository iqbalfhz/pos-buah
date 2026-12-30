use app::actions;
use app::actions::sales::{Payment, SaleLine};
use app::models::{PaymentMethod, Product, STORE_TIMEZONE, Shift, ShiftKind, User};
use laravel::model::create;
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn karyawan_open_a_shift_before_working(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().create().await?;
    app.travel_to(store_time(8, 0));

    for url in ["/", "/stock-entries/create"] {
        app.get(url)
            .acting_as(&karyawan)
            .await
            .assert_redirect_to("/shifts/create");
    }

    app.post("/shifts")
        .acting_as(&karyawan)
        .json(json!({ "kind": "shift_1", "opening_cash": 500_000 }))
        .await
        .assert_redirect_to("/sales/create");

    let shift = Shift::open_for(&karyawan).await?.expect("the shift should be open");
    assert_eq!((shift.kind, shift.opening_cash), (ShiftKind::Shift1, 500_000));
    assert_eq!(shift.opened_at, store_time(8, 0).timestamp());

    app.get("/").acting_as(&karyawan).await.assert_ok();
    // Logging in again continues the open shift instead of starting another...
    app.get("/shifts/create")
        .acting_as(&karyawan)
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn pemilik_work_without_a_shift(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn shift_choices_follow_the_clock(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().create().await?;

    app.travel_to(store_time(14, 59));
    assert_choices(&app, &karyawan, &[ShiftKind::Shift1]).await;
    assert_choices(&app, &pemilik, &[ShiftKind::Reguler, ShiftKind::Shift1]).await;

    app.travel_to(store_time(15, 0));
    assert_choices(&app, &karyawan, &[ShiftKind::Shift2]).await;
    assert_choices(&app, &pemilik, &[ShiftKind::Reguler, ShiftKind::Shift2]).await;

    for kind in ["shift_1", "reguler"] {
        app.post("/shifts")
            .acting_as(&karyawan)
            .json(json!({ "kind": kind, "opening_cash": 500_000 }))
            .await
            .assert_invalid(&["kind"]);
    }
    assert!(Shift::open_for(&karyawan).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn shift_1_logs_out_at_three(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().create().await?;
    app.travel_to(store_time(8, 0));
    actions::shifts::open(&karyawan, ShiftKind::Shift1, 500_000).await?;

    app.travel_to(store_time(14, 59));
    app.get("/").acting_as(&karyawan).await.assert_ok();

    app.travel_to(store_time(15, 0));
    app.get("/")
        .acting_as(&karyawan)
        .await
        .assert_redirect_to("/login")
        .assert_guest()
        .assert_session_has(
            "status",
            "Shift 1 selesai jam 15.00. Kalau lembur, login lagi dan pilih Shift 2.",
        );

    let shift = latest_shift_of(&karyawan).await?;
    assert_eq!(shift.closed_at, Some(store_time(15, 0).timestamp()));
    assert_eq!(shift.counted_cash, None, "an uncounted shift stays \"belum dihitung\"");

    Ok(())
}

#[laravel::test]
async fn reguler_and_shift_2_run_past_their_hours(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().create().await?;

    app.travel_to(store_time(8, 0));
    actions::shifts::open(&pemilik, ShiftKind::Reguler, 500_000).await?;
    app.travel_to(store_time(15, 30));
    app.get("/").acting_as(&pemilik).await.assert_ok();
    assert!(Shift::open_for(&pemilik).await?.is_some());

    actions::shifts::open(&karyawan, ShiftKind::Shift2, 500_000).await?;
    app.travel_to(store_time(23, 30));
    app.get("/").acting_as(&karyawan).await.assert_ok();
    assert!(Shift::open_for(&karyawan).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn opening_a_shift_ends_the_one_left_open(app: Application) -> laravel::Result<()> {
    let first = User::factory().create().await?;
    let second = User::factory().create().await?;
    app.travel_to(store_time(15, 0));
    actions::shifts::open(&first, ShiftKind::Shift2, 500_000).await?;

    app.travel_to(store_time(16, 0));
    actions::shifts::open(&second, ShiftKind::Shift2, 300_000).await?;

    let left_open = latest_shift_of(&first).await?;
    assert_eq!(left_open.closed_at, Some(store_time(16, 0).timestamp()));
    assert_eq!(left_open.counted_cash, None);
    assert!(Shift::open_for(&second).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn closing_a_shift_shows_the_drawer_difference(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().create().await?;
    app.travel_to(store_time(8, 0));
    let shift = actions::shifts::open(&karyawan, ShiftKind::Shift1, 500_000).await?;
    let shift_url = format!("/shifts/{}", shift.id);
    let parsel = create!(Product::factory().paket() { price: 42_500_u32 }).await?;
    let one_parsel = [SaleLine {
        product_id: parsel.id,
        quantity: 1,
        discount: 0,
    }];
    actions::sales::record(
        &karyawan,
        &shift,
        str::uuid(),
        &one_parsel,
        0,
        &Payment {
            method: PaymentMethod::Cash,
            paid_amount: Some(50_000),
            cash_part: None,
            customer_id: None,
        },
    )
    .await?;
    actions::sales::record(
        &karyawan,
        &shift,
        str::uuid(),
        &one_parsel,
        0,
        &Payment {
            method: PaymentMethod::Qris,
            paid_amount: None,
            cash_part: None,
            customer_id: None,
        },
    )
    .await?;

    app.travel_to(store_time(14, 50));
    app.get(format!("{shift_url}/edit"))
        .acting_as(&karyawan)
        .await
        .assert_ok();
    app.put(&shift_url)
        .acting_as(&karyawan)
        .json(json!({ "cash_count": { "100000": 5, "20000": 2, "500": 0 } }))
        .await
        .assert_redirect_to(&shift_url);

    let shift = Shift::find_or_fail(shift.id).await?;
    assert_eq!(shift.closed_at, Some(store_time(14, 50).timestamp()));
    assert_eq!(shift.counted_cash, Some(540_000));

    // Rp500.000 opening cash plus the one cash sale; the QRIS sale never reaches the drawer...
    app.get(&shift_url)
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .component("Shifts/Show")
        .equals("shown_shift.cash_count", json!({ "100000": 5, "20000": 2, "500": 0 }))
        .equals("drawer.expected_cash", 542_500)
        .equals("drawer.cash_difference", -2_500);

    Ok(())
}

#[laravel::test]
async fn cashiers_close_only_their_own_open_shift(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().create().await?;
    let mut shift = actions::shifts::open(&karyawan, ShiftKind::Shift2, 500_000).await?;
    let shift_url = format!("/shifts/{}", shift.id);
    let other = User::factory().on_shift().create().await?;

    app.put(&shift_url)
        .acting_as(&other)
        .json(json!({ "cash_count": { "100": 0 } }))
        .await
        .assert_forbidden();

    actions::shifts::close(&mut shift, Some(500_000)).await?;
    actions::shifts::open(&karyawan, ShiftKind::Shift2, 500_000).await?;
    app.put(&shift_url)
        .acting_as(&karyawan)
        .json(json!({ "cash_count": { "100": 0 } }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_drawer_is_counted_in_notes_and_coins_rupiah_has(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().create().await?;
    let shift = actions::shifts::open(&karyawan, ShiftKind::Shift2, 500_000).await?;
    let shift_url = format!("/shifts/{}", shift.id);

    for (closing, field) in [
        (json!({ "counted_cash": 500_000 }), "cash_count"),
        (json!({ "cash_count": { "7000": 1 } }), "cash_count"),
        (json!({ "cash_count": { "100000": 10_001 } }), "cash_count.100000"),
    ] {
        app.put(&shift_url)
            .acting_as(&karyawan)
            .json(closing)
            .await
            .assert_invalid(&[field]);
    }
    assert_eq!(Shift::find_or_fail(shift.id).await?.closed_at, None);

    Ok(())
}

fn store_time(hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, 21)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}

async fn assert_choices(app: &Application, user: &User, kinds: &[ShiftKind]) {
    app.get("/shifts/create")
        .acting_as(user)
        .await
        .assert_inertia()
        .component("Shifts/Create")
        .equals("kinds", kinds);
}

async fn latest_shift_of(user: &User) -> laravel::Result<Shift> {
    Shift::query()
        .filter(Shift::user_id.eq(user.id))
        .latest(Shift::opened_at)
        .first_or_fail()
        .await
}

#[laravel::test]
async fn shift_pages_leave_the_open_shift_alone(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let karyawan = User::factory().on_shift().create().await?;
    let own = Shift::open_for(&pemilik).await?.expect("pemilik should be on shift");
    let other = Shift::open_for(&karyawan).await?.expect("karyawan should be on shift");

    // The top bar closes the shift in the shared `shift`, so a page's own shift goes by another name...
    app.get(format!("/shifts/{}", other.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Shifts/Show")
        .equals("shift.id", own.id)
        .equals("shown_shift.id", other.id);
    app.get(format!("/shifts/{}/edit", own.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Shifts/Edit")
        .equals("closing_shift.id", own.id)
        .has("shift.ends_at");

    Ok(())
}
