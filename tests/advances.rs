use app::actions;
use app::models::{Advance, Payroll, STORE_TIMEZONE, Shift, ShiftKind, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

const SHIFT_WAGE: u32 = 80_000;

#[laravel::test]
async fn kasbon_from_the_drawer_comes_off_what_it_should_hold(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan("Rina").await?;
    let budi = karyawan("Budi").await?;
    app.travel_to(store_time(21, 8, 0));
    let shift = actions::shifts::open(&budi, ShiftKind::Shift1, 100_000).await?;

    app.get(advances_url(&rina))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Users/Advances/Index")
        .equals("account.id", rina.id)
        .equals("owed", 0)
        .equals("drawer.cashier", "Budi");

    for (advance, field) in [
        (json!({ "amount": 50_000 }), "from_drawer"),
        (json!({ "from_drawer": true }), "amount"),
        (json!({ "amount": 0, "from_drawer": true }), "amount"),
        (json!({ "amount": 100_001, "from_drawer": true }), "from_drawer"),
    ] {
        give(&app, &pemilik, &rina, advance).await.assert_invalid(&[field]);
    }
    assert_eq!(Advance::query().count().await?, 0);

    give(
        &app,
        &pemilik,
        &rina,
        json!({ "amount": 50_000, "note": "Beli obat", "from_drawer": true }),
    )
    .await
    .assert_redirect_to(advances_url(&rina));
    give(&app, &pemilik, &rina, json!({ "amount": 30_000, "from_drawer": false }))
        .await
        .assert_redirect();

    let shift = Shift::find_or_fail(shift.id).await?;
    assert_eq!(shift.expected_cash().await?, 50_000);
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&budi)
        .await
        .assert_inertia()
        .equals("drawer.advances", 50_000)
        .equals("drawer.expected_cash", 50_000);
    app.get(advances_url(&rina))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("owed", 80_000)
        .has_count("advances", 2)
        .equals("advances.0.amount", 30_000)
        .equals("advances.0.from_drawer", false)
        .equals("advances.1.note", "Beli obat")
        .equals("advances.1.from_drawer", true)
        .equals("advances.1.recorded_by", pemilik.name.as_str());
    app.get("/payrolls").acting_as(&pemilik).await.assert_inertia().equals(
        "advances",
        json!([
            { "id": budi.id, "name": "Budi", "owed": 0 },
            { "id": rina.id, "name": "Rina", "owed": 80_000 },
        ]),
    );

    Ok(())
}

#[laravel::test]
async fn wages_pay_kasbon_back_and_a_cancelled_payment_owes_it_again(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan("Rina").await?;
    app.travel_to(store_time(21, 7, 0));
    actions::advances::record(&pemilik, &rina, 30_000, None, false).await?;
    work(&app, &rina, (21, 8, 0), (21, 14, 50)).await?;

    app.get(format!("/users/{}/payrolls/create?last_day=2026-12-21", rina.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("owed_advances", 30_000);
    for (payment, field) in [
        (
            json!({ "advance_deduction": 30_001, "total": 49_999 }),
            "advance_deduction",
        ),
        (
            json!({ "bonus": 0, "deduction": 60_000, "note": "Laci kurang", "advance_deduction": 30_000, "total": 0 }),
            "advance_deduction",
        ),
    ] {
        let mut payment = payment;
        payment["last_day"] = json!("2026-12-21");
        pay(&app, &pemilik, &rina, payment).await.assert_invalid(&[field]);
    }

    pay(
        &app,
        &pemilik,
        &rina,
        json!({ "last_day": "2026-12-21", "advance_deduction": 20_000, "total": 60_000 }),
    )
    .await
    .assert_redirect_to("/payrolls");

    let payroll = Payroll::query().first_or_fail().await?;
    assert_eq!((payroll.advance_deduction, payroll.total), (20_000, 60_000));
    assert_eq!(Advance::owed_by(rina.id).await?, 10_000);
    // The kasbon was part of the wages, so the report counts all of them.
    app.get("/reports?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("net_profit.wages", 80_000);

    actions::payrolls::cancel(&pemilik, &payroll, "Salah hitung").await?;
    assert_eq!(Advance::owed_by(rina.id).await?, 30_000);
    app.get("/reports?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("net_profit.wages", 0);

    // Kasbon lists only the wages that took some of it and still stand.
    pay(
        &app,
        &pemilik,
        &rina,
        json!({ "last_day": "2026-12-21", "advance_deduction": 0, "total": 80_000 }),
    )
    .await
    .assert_redirect_to("/payrolls");
    app.get(advances_url(&rina))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("owed", 30_000)
        .has_count("deductions", 0);

    Ok(())
}

#[laravel::test]
async fn kasbon_is_cancelled_while_its_drawer_is_open_and_before_wages_took_it(
    app: Application,
) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan("Rina").await?;
    let budi = karyawan("Budi").await?;
    app.travel_to(store_time(21, 8, 0));
    let mut shift = actions::shifts::open(&budi, ShiftKind::Shift1, 100_000).await?;
    let mistake = actions::advances::record(&pemilik, &rina, 40_000, None, true).await?;
    let counted = actions::advances::record(&pemilik, &rina, 10_000, None, true).await?;

    cancel(&app, &pemilik, &mistake, "").await.assert_invalid(&["reason"]);
    cancel(&app, &pemilik, &mistake, "Salah orang")
        .await
        .assert_redirect_to(advances_url(&rina));
    cancel(&app, &pemilik, &mistake, "Lagi")
        .await
        .assert_invalid(&["reason"]);
    assert_eq!(Shift::find_or_fail(shift.id).await?.expected_cash().await?, 90_000);
    let mistake = Advance::find_or_fail(mistake.id).await?;
    assert!(mistake.cancelled_at.is_some());
    assert_eq!(mistake.cancelled_by, Some(pemilik.id));
    assert_eq!(mistake.cancel_reason.as_deref(), Some("Salah orang"));

    // A counted drawer stays as it was counted.
    app.travel_to(store_time(21, 14, 50));
    actions::shifts::close(&mut shift, Some(90_000)).await?;
    cancel(&app, &pemilik, &counted, "Telat").await.assert_forbidden();

    // Wages took the kasbon off already, so it can't be undone without the payment.
    let outside = actions::advances::record(&pemilik, &rina, 20_000, None, false).await?;
    work(&app, &rina, (22, 8, 0), (22, 14, 50)).await?;
    pay(
        &app,
        &pemilik,
        &rina,
        json!({ "last_day": "2026-12-22", "advance_deduction": 25_000, "total": 55_000 }),
    )
    .await
    .assert_redirect_to("/payrolls");
    cancel(&app, &pemilik, &outside, "Salah catat")
        .await
        .assert_invalid(&["reason"]);
    // What wages haven't taken yet can still be undone.
    actions::advances::record(&pemilik, &rina, 5_000, None, false).await?;
    app.get(advances_url(&rina))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("owed", 10_000)
        .has_count("advances", 4)
        .equals("advances.0.can_cancel", true)
        .equals("advances.1.can_cancel", false)
        .equals("advances.2.can_cancel", false)
        .equals("advances.3.can_cancel", false)
        .has_count("deductions", 1)
        .equals("deductions.0.advance_deduction", 25_000);

    Ok(())
}

#[laravel::test]
async fn kasbon_is_cancelled_once_even_while_more_is_owed(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan("Rina").await?;
    app.travel_to(store_time(21, 8, 0));
    let mistake = actions::advances::record(&pemilik, &rina, 30_000, None, false).await?;

    // All that is owed is this kasbon, so wages took none of it.
    cancel(&app, &pemilik, &mistake, "Salah catat")
        .await
        .assert_redirect_to(advances_url(&rina));
    actions::advances::record(&pemilik, &rina, 50_000, None, false).await?;
    cancel(&app, &pemilik, &mistake, "Lagi")
        .await
        .assert_invalid(&["reason"]);

    let mistake = Advance::find_or_fail(mistake.id).await?;
    assert_eq!(mistake.cancel_reason.as_deref(), Some("Salah catat"));
    assert_eq!(Advance::owed_by(rina.id).await?, 50_000);

    Ok(())
}

#[laravel::test]
async fn only_pemilik_give_kasbon_and_only_to_karyawan(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let other_pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan("Rina").await?;
    let budi = karyawan("Budi").await?;
    app.travel_to(store_time(21, 8, 0));
    actions::shifts::open(&budi, ShiftKind::Shift1, 100_000).await?;
    let advance = actions::advances::record(&pemilik, &rina, 10_000, None, false).await?;

    app.get(advances_url(&rina)).acting_as(&budi).await.assert_forbidden();
    give(&app, &budi, &rina, json!({ "amount": 10_000, "from_drawer": true }))
        .await
        .assert_forbidden();
    cancel(&app, &budi, &advance, "Salah").await.assert_forbidden();
    app.get(advances_url(&other_pemilik))
        .acting_as(&pemilik)
        .await
        .assert_forbidden();
    give(
        &app,
        &pemilik,
        &other_pemilik,
        json!({ "amount": 10_000, "from_drawer": false }),
    )
    .await
    .assert_forbidden();
    app.get("/payrolls")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("advances", 2);

    assert_eq!(Advance::query().count().await?, 1);

    Ok(())
}

async fn karyawan(name: &str) -> laravel::Result<User> {
    create!(User::factory() {
        name,
        shift_wage: SHIFT_WAGE,
    })
    .await
}

/// Works one Shift 1 between two times in December 2026, as (day, hour, minute).
async fn work(
    app: &Application,
    user: &User,
    opened_at: (i8, i8, i8),
    closed_at: (i8, i8, i8),
) -> laravel::Result<Shift> {
    let (day, hour, minute) = opened_at;
    app.travel_to(store_time(day, hour, minute));
    let mut shift = actions::shifts::open(user, ShiftKind::Shift1, 0).await?;
    let (day, hour, minute) = closed_at;
    app.travel_to(store_time(day, hour, minute));
    actions::shifts::close(&mut shift, Some(0)).await?;

    Ok(shift)
}

async fn give(app: &Application, user: &User, karyawan: &User, advance: Value) -> TestResponse {
    app.post(advances_url(karyawan)).acting_as(user).json(advance).await
}

async fn cancel(app: &Application, user: &User, advance: &Advance, reason: &str) -> TestResponse {
    app.post(format!("/advances/{}/cancellations", advance.id))
        .acting_as(user)
        .json(json!({ "reason": reason }))
        .await
}

async fn pay(app: &Application, user: &User, karyawan: &User, payment: Value) -> TestResponse {
    app.post(format!("/users/{}/payrolls", karyawan.id))
        .acting_as(user)
        .json(payment)
        .await
}

fn advances_url(karyawan: &User) -> String {
    format!("/users/{}/advances", karyawan.id)
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's time zone exists")
}
