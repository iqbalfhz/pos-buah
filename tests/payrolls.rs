use app::actions;
use app::models::{OfflinePass, Payroll, STORE_TIMEZONE, Shift, ShiftKind, User};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

const SHIFT_WAGE: u32 = 80_000;
const OVERTIME_WAGE: u32 = 15_000;

#[laravel::test]
async fn wages_come_from_shifts_and_overtime(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    work(&app, &rina, ShiftKind::Shift1, (21, 8, 0), (21, 14, 50)).await?;
    let late = work(&app, &rina, ShiftKind::Shift2, (21, 15, 0), (21, 23, 30)).await?;
    approve_overtime(&app, &pemilik, &late, "1").await.assert_redirect();

    app.get("/payrolls")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Payrolls/Index")
        .has_count("unpaid", 1)
        .equals("unpaid.0.wages", 2 * 80_000 + 22_500);
    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Users/Payrolls/Create")
        .equals("last_day", "2026-12-21")
        .equals("shift_count", 2)
        .equals("overtime_minutes", 90)
        .equals("wages", 2 * 80_000 + 22_500)
        .has_count("shifts", 2);

    Ok(())
}

#[laravel::test]
async fn reopening_a_shift_does_not_pay_it_twice(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    work(&app, &rina, ShiftKind::Shift1, (21, 8, 0), (21, 9, 0)).await?;
    work(&app, &rina, ShiftKind::Shift1, (21, 9, 5), (21, 10, 0)).await?;

    pay(
        &app,
        &pemilik,
        &rina,
        json!({ "last_day": "2026-12-21", "total": 80_000 }),
    )
    .await
    .assert_redirect_to("/payrolls");

    // Not even when the shift was paid before it was opened again...
    work(&app, &rina, ShiftKind::Shift1, (21, 10, 5), (21, 11, 0)).await?;
    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts", 1)
        .equals("shift_count", 0)
        .equals("wages", 0);

    Ok(())
}

#[laravel::test]
async fn only_finished_shifts_up_to_the_chosen_day_count(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    let budi = karyawan().await?;
    work(&app, &rina, ShiftKind::Shift2, (20, 15, 0), (20, 22, 0)).await?;
    work(&app, &budi, ShiftKind::Shift1, (21, 8, 0), (21, 14, 50)).await?;
    work(&app, &rina, ShiftKind::Shift2, (21, 15, 0), (21, 22, 0)).await?;
    app.travel_to(store_time((22, 8, 0)));
    actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;

    for (last_day, shifts) in [("2026-12-19", 0), ("2026-12-20", 1), ("2026-12-22", 2)] {
        app.get(payrolls_url(&rina, &format!("/create?last_day={last_day}")))
            .acting_as(&pemilik)
            .await
            .assert_inertia()
            .equals("shift_count", shifts);
    }

    Ok(())
}

#[laravel::test]
async fn a_payment_covers_its_shifts_once_and_keeps_its_numbers(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let mut rina = karyawan().await?;
    work(&app, &rina, ShiftKind::Shift1, (20, 8, 0), (20, 14, 50)).await?;
    let late = work(&app, &rina, ShiftKind::Shift2, (21, 15, 0), (21, 23, 30)).await?;
    approve_overtime(&app, &pemilik, &late, "1").await.assert_redirect();
    let payment = json!({
        "last_day": "2026-12-21",
        "bonus": 50_000,
        "deduction": 5_000,
        "note": "Bonus lebaran, laci kurang 5.000",
        "total": 2 * 80_000 + 22_500 + 45_000,
    });

    pay(&app, &pemilik, &rina, payment.clone())
        .await
        .assert_redirect_to("/payrolls");
    pay(&app, &pemilik, &rina, payment).await.assert_invalid(&["total"]);
    update!(rina {
        shift_wage: 100_000_u32
    })
    .await?;

    let payroll = Payroll::query().first_or_fail().await?;
    assert_eq!(Payroll::query().count().await?, 1);
    assert_eq!((payroll.user_id, payroll.total), (rina.id, 227_500));
    assert_eq!((payroll.shift_count, payroll.shift_wage), (2, SHIFT_WAGE));
    assert_eq!((payroll.overtime_minutes, payroll.overtime_wage), (90, OVERTIME_WAGE));
    assert_eq!(
        (payroll.first_day, payroll.last_day),
        (civil::date(2026, 12, 20), civil::date(2026, 12, 21))
    );
    assert_eq!(
        Shift::query().filter(Shift::payroll_id.eq(payroll.id)).count().await?,
        2
    );

    Ok(())
}

#[laravel::test]
async fn pemilik_pay_exactly_what_they_saw(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    work(&app, &rina, ShiftKind::Shift1, (21, 8, 0), (21, 14, 50)).await?;
    // This one closed after pemilik opened the page...
    work(&app, &rina, ShiftKind::Shift2, (21, 15, 0), (21, 22, 0)).await?;

    pay(
        &app,
        &pemilik,
        &rina,
        json!({ "last_day": "2026-12-21", "total": 80_000 }),
    )
    .await
    .assert_invalid(&["total"]);

    assert_eq!(Payroll::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn adjustments_need_a_note_and_never_exceed_the_wages(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    work(&app, &rina, ShiftKind::Shift1, (21, 8, 0), (21, 14, 50)).await?;

    for (adjustment, field) in [
        (json!({ "bonus": 10_000, "total": 90_000 }), "note"),
        (json!({ "deduction": 10_000, "total": 70_000 }), "note"),
        (
            json!({ "deduction": 80_001, "note": "Kasbon", "total": 0 }),
            "deduction",
        ),
        (json!({ "bonus": u32::MAX, "note": "Salah ketik", "total": 0 }), "bonus"),
    ] {
        let mut payment = adjustment;
        payment["last_day"] = json!("2026-12-21");
        pay(&app, &pemilik, &rina, payment).await.assert_invalid(&[field]);
    }

    assert_eq!(Payroll::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn karyawan_without_a_wage_are_not_paid_yet(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let budi = User::factory().create().await?;
    work(&app, &budi, ShiftKind::Shift1, (21, 8, 0), (21, 14, 50)).await?;

    pay(&app, &pemilik, &budi, json!({ "last_day": "2026-12-21", "total": 0 }))
        .await
        .assert_invalid(&["total"]);

    assert_eq!(Shift::query().filter(Shift::payroll_id.is_null()).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn offline_shifts_are_paid_once_pemilik_check_them(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    work(&app, &rina, ShiftKind::Shift1, (21, 8, 0), (21, 14, 50)).await?;
    let offline = work_offline(&app, &rina, (21, 15, 0), (21, 22, 30)).await?;

    app.get("/payrolls")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("unpaid.0.wages", 80_000)
        .equals("unpaid.0.waiting_shifts", 1);
    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts", 1)
        .has_count("waiting_shifts", 1)
        .equals("waiting_shifts.0.id", offline.id);
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts_to_review", 1);
    app.get(format!("/shifts/{}", offline.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("can_review", true)
        .equals("cashier", rina.name.as_str())
        .equals("overtime_minutes", 30);

    review(&app, &pemilik, &offline, "1")
        .await
        .assert_redirect_to(format!("/shifts/{}", offline.id));
    // ...and its overtime waits for an answer of its own.
    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("waiting_shifts", 1);
    approve_overtime(&app, &pemilik, &offline, "1").await.assert_redirect();

    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts", 2)
        .has_count("waiting_shifts", 0)
        .equals("wages", 2 * 80_000 + 7_500);
    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts_to_review", 0);

    Ok(())
}

#[laravel::test]
async fn a_shift_pemilik_refuse_is_never_paid(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    let made_up = work_offline(&app, &rina, (20, 15, 0), (20, 23, 59)).await?;

    review(&app, &pemilik, &made_up, "0")
        .await
        .assert_redirect_to(format!("/shifts/{}", made_up.id));

    app.get("/payrolls")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("unpaid", 0);
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts_to_review", 0);
    pay(&app, &pemilik, &rina, json!({ "last_day": "2026-12-21", "total": 0 }))
        .await
        .assert_invalid(&["total"]);

    // Until the shift is paid, pemilik may change their mind...
    app.get(format!("/shifts/{}", made_up.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("can_review", true);
    review(&app, &pemilik, &made_up, "1").await.assert_redirect();
    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("waiting_shifts", 1)
        .equals("waiting_shifts.0.overtime_waits", true);

    Ok(())
}

#[laravel::test]
async fn only_pemilik_check_shifts_and_only_before_paying(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    let offline = work_offline(&app, &rina, (21, 15, 0), (21, 22, 0)).await?;
    actions::shifts::open(&rina, ShiftKind::Shift2, 0).await?;

    review(&app, &rina, &offline, "1").await.assert_forbidden();
    assert!(Shift::find_or_fail(offline.id).await?.needs_review);
    app.get(format!("/shifts/{}", offline.id))
        .acting_as(&rina)
        .await
        .assert_inertia()
        .equals("can_review", false);

    review(&app, &pemilik, &offline, "1").await.assert_redirect();
    pay(
        &app,
        &pemilik,
        &rina,
        json!({ "last_day": "2026-12-21", "total": 80_000 }),
    )
    .await
    .assert_redirect_to("/payrolls");

    review(&app, &pemilik, &offline, "0").await.assert_forbidden();
    assert!(!Shift::find_or_fail(offline.id).await?.pay_refused);

    Ok(())
}

#[laravel::test]
async fn overtime_is_paid_once_pemilik_approve_it(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    let own = work(&app, &pemilik, ShiftKind::Reguler, (20, 15, 0), (20, 23, 0)).await?;
    work(&app, &rina, ShiftKind::Shift1, (21, 8, 0), (21, 14, 50)).await?;
    let late = work(&app, &rina, ShiftKind::Shift2, (21, 15, 0), (21, 23, 30)).await?;

    app.get("/payrolls")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("unpaid.0.wages", 80_000)
        .equals("unpaid.0.overtime_minutes", 0)
        .equals("unpaid.0.waiting_shifts", 1);
    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts", 1)
        .has_count("waiting_shifts", 1)
        .equals("waiting_shifts.0.overtime_waits", true);
    // Pemilik's own overtime isn't paid, so it waits for nobody.
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts_to_review", 1)
        .equals("shifts_to_review.0.id", late.id);
    app.get(format!("/shifts/{}", own.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("can_review_overtime", false);
    app.get(format!("/shifts/{}", late.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("can_review_overtime", true)
        .equals("can_review", false);

    approve_overtime(&app, &pemilik, &late, "1")
        .await
        .assert_redirect_to(format!("/shifts/{}", late.id));

    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts", 2)
        .has_count("waiting_shifts", 0)
        .equals("overtime_minutes", 90)
        .equals("wages", 2 * 80_000 + 22_500);
    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts_to_review", 0);

    Ok(())
}

#[laravel::test]
async fn rejected_overtime_leaves_the_shift_wage_only(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    let late = work(&app, &rina, ShiftKind::Shift2, (21, 15, 0), (21, 23, 30)).await?;

    approve_overtime(&app, &pemilik, &late, "0")
        .await
        .assert_redirect_to(format!("/shifts/{}", late.id));

    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts", 1)
        .equals("shifts.0.overtime_approved", false)
        .equals("overtime_minutes", 0)
        .equals("wages", 80_000);
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("shifts_to_review", 0);

    // Until the shift is paid, pemilik may change their mind...
    app.get(format!("/shifts/{}", late.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("can_review_overtime", true);
    approve_overtime(&app, &pemilik, &late, "1").await.assert_redirect();
    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("wages", 80_000 + 22_500);

    Ok(())
}

#[laravel::test]
async fn only_pemilik_decide_overtime_and_only_before_paying(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = karyawan().await?;
    let early = work(&app, &rina, ShiftKind::Shift1, (20, 8, 0), (20, 14, 50)).await?;
    let late = work(&app, &rina, ShiftKind::Shift2, (21, 15, 0), (21, 23, 30)).await?;
    actions::shifts::open(&rina, ShiftKind::Shift2, 0).await?;

    approve_overtime(&app, &rina, &late, "1").await.assert_forbidden();
    assert_eq!(Shift::find_or_fail(late.id).await?.overtime_approved, None);
    app.get(format!("/shifts/{}", late.id))
        .acting_as(&rina)
        .await
        .assert_inertia()
        .equals("can_review_overtime", false);
    approve_overtime(&app, &pemilik, &early, "1")
        .await
        .assert_invalid(&["is_approved"]);
    assert_eq!(Shift::find_or_fail(early.id).await?.overtime_approved, None);

    approve_overtime(&app, &pemilik, &late, "1").await.assert_redirect();
    pay(
        &app,
        &pemilik,
        &rina,
        json!({ "last_day": "2026-12-21", "total": 2 * 80_000 + 22_500 }),
    )
    .await
    .assert_redirect_to("/payrolls");

    approve_overtime(&app, &pemilik, &late, "0").await.assert_forbidden();
    assert_eq!(Shift::find_or_fail(late.id).await?.overtime_approved, Some(true));

    Ok(())
}

#[laravel::test]
async fn wages_are_set_and_seen_by_pemilik_only(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let other_pemilik = User::factory().pemilik().create().await?;
    let rina = User::factory().on_shift().create().await?;

    app.put(format!("/users/{}", rina.id))
        .acting_as(&pemilik)
        .json(json!({
            "name": "Rina",
            "username": "rina",
            "shift_wage": SHIFT_WAGE,
            "overtime_wage": OVERTIME_WAGE,
            "is_active": true,
        }))
        .await
        .assert_redirect_to("/users");
    let rina = User::find_or_fail(rina.id).await?;
    assert_eq!((rina.shift_wage, rina.overtime_wage), (SHIFT_WAGE, OVERTIME_WAGE));

    app.get("/")
        .acting_as(&rina)
        .await
        .assert_inertia()
        .missing("user.shift_wage")
        .missing("user.overtime_wage");
    app.get("/payrolls").acting_as(&rina).await.assert_forbidden();
    app.get(payrolls_url(&rina, "/create"))
        .acting_as(&rina)
        .await
        .assert_forbidden();
    let payment = json!({ "last_day": "2026-12-21", "total": 0 });
    pay(&app, &rina, &rina, payment.clone()).await.assert_forbidden();
    // Pemilik keep the profit instead of a wage...
    pay(&app, &pemilik, &other_pemilik, payment).await.assert_forbidden();

    Ok(())
}

async fn karyawan() -> laravel::Result<User> {
    create!(User::factory() {
        shift_wage: SHIFT_WAGE,
        overtime_wage: OVERTIME_WAGE,
    })
    .await
}

/// Works one shift between two times in December 2026, as (day, hour, minute).
async fn work(
    app: &Application,
    user: &User,
    kind: ShiftKind,
    opened_at: (i8, i8, i8),
    closed_at: (i8, i8, i8),
) -> laravel::Result<Shift> {
    app.travel_to(store_time(opened_at));
    let mut shift = actions::shifts::open(user, kind, 0).await?;
    app.travel_to(store_time(closed_at));
    actions::shifts::close(&mut shift, Some(0)).await?;

    Ok(shift)
}

/// Works one Shift 2 that the cashier PC opened and closed without internet.
async fn work_offline(
    app: &Application,
    user: &User,
    opened_at: (i8, i8, i8),
    closed_at: (i8, i8, i8),
) -> laravel::Result<Shift> {
    let uuid = str::uuid();
    app.travel_to(store_time(closed_at));
    app.post("/offline-shifts")
        .acting_as(user)
        .json(json!({
            "uuid": uuid,
            "offline_pass": OfflinePass::issue(user)?,
            "kind": "shift_2",
            "opening_cash": 0,
            "opened_at": store_time(opened_at).timestamp(),
            "closed_at": store_time(closed_at).timestamp(),
            "counted_cash": 0,
        }))
        .await
        .assert_no_content();

    Shift::query().filter(Shift::uuid.eq(uuid)).first_or_fail().await
}

/// Sends what the shift page's buttons send: "1" to pay the shift, "0" to refuse it.
async fn review(app: &Application, user: &User, shift: &Shift, is_paid: &str) -> TestResponse {
    app.post(format!("/shifts/{}/reviews", shift.id))
        .acting_as(user)
        .json(json!({ "is_paid": is_paid }))
        .await
}

/// Sends what the overtime buttons send: "1" to approve it, "0" to reject it.
async fn approve_overtime(app: &Application, user: &User, shift: &Shift, is_approved: &str) -> TestResponse {
    app.post(format!("/shifts/{}/overtime-approvals", shift.id))
        .acting_as(user)
        .json(json!({ "is_approved": is_approved }))
        .await
}

async fn pay(app: &Application, user: &User, karyawan: &User, payment: Value) -> TestResponse {
    app.post(payrolls_url(karyawan, "")).acting_as(user).json(payment).await
}

fn payrolls_url(karyawan: &User, rest: &str) -> String {
    format!("/users/{}/payrolls{rest}", karyawan.id)
}

fn store_time((day, hour, minute): (i8, i8, i8)) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's time zone exists")
}
