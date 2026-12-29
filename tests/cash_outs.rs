use app::actions;
use app::models::{CashOut, STORE_TIMEZONE, ShiftKind, User};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn cash_taken_from_the_drawer_comes_off_what_it_should_hold(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    let mut shift = actions::shifts::open(&kasir, ShiftKind::Shift2, 100_000).await?;

    take(&app, &kasir, "biaya_toko", 20_000, "Plastik kresek")
        .await
        .assert_redirect_to("/cash-outs/create");
    take(&app, &kasir, "diambil_pemilik", 50_000, "Dititip ke Pak Iqbal")
        .await
        .assert_redirect_to("/cash-outs/create");

    let cash_outs = CashOut::query().order_by(CashOut::id).get().await?;
    assert_eq!(cash_outs.len(), 2);
    assert!(
        cash_outs
            .iter()
            .all(|cash_out| (cash_out.shift_id, cash_out.user_id) == (shift.id, kasir.id))
    );
    assert_eq!(cash_outs[0].note, "Plastik kresek");
    assert_eq!(shift.expected_cash().await?, 30_000);

    app.get("/cash-outs/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("CashOuts/Create")
        .equals("drawer.shift_id", shift.id)
        .equals("drawer.cashier", kasir.name.as_str())
        .equals("drawer.expected_cash", 30_000)
        .has_count("drawer.cash_outs", 2)
        .equals("drawer.cash_outs.0.kind", "biaya_toko")
        .equals("drawer.cash_outs.0.amount", 20_000)
        .equals("drawer.cash_outs.0.user_name", kasir.name.as_str());

    actions::shifts::close(&mut shift, Some(30_000)).await?;
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("drawer.expected_cash", 30_000)
        .equals("drawer.cash_taken_out", 70_000)
        .equals("drawer.cash_difference", 0);

    Ok(())
}

#[laravel::test]
async fn a_cash_out_has_a_kind_a_note_and_no_more_than_the_drawer_holds(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    actions::shifts::open(&kasir, ShiftKind::Shift2, 100_000).await?;

    take(&app, &kasir, "gaji", 10_000, "Uang makan")
        .await
        .assert_invalid(&["kind"]);
    take(&app, &kasir, "biaya_toko", 0, "Plastik")
        .await
        .assert_invalid(&["amount"]);
    take(&app, &kasir, "biaya_toko", 10_000, "  ")
        .await
        .assert_invalid(&["note"]);
    take(&app, &kasir, "biaya_toko", 10_000, &"x".repeat(256))
        .await
        .assert_invalid(&["note"]);
    take(&app, &kasir, "biaya_toko", 100_001, "Es batu")
        .await
        .assert_invalid(&["amount"]);
    assert_eq!(CashOut::query().count().await?, 0);

    take(&app, &kasir, "biaya_toko", 100_000, "Es batu")
        .await
        .assert_redirect();
    take(&app, &kasir, "biaya_toko", 1, "Parkir")
        .await
        .assert_invalid(&["amount"]);
    assert_eq!(CashOut::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn pemilik_take_cash_from_whichever_shift_is_running(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;

    take(&app, &pemilik, "diambil_pemilik", 10_000, "Setor ke bank")
        .await
        .assert_invalid(&["amount"]);
    app.get("/cash-outs/create")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("drawer", json!(null));

    let kasir = User::factory().create().await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 200_000).await?;
    take(&app, &pemilik, "diambil_pemilik", 150_000, "Setor ke bank")
        .await
        .assert_redirect();

    let cash_out = CashOut::query().first_or_fail().await?;
    assert_eq!((cash_out.shift_id, cash_out.user_id), (shift.id, pemilik.id));
    app.get("/cash-outs/create")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("drawer.shift_id", shift.id)
        .equals("drawer.cashier", kasir.name.as_str())
        .equals("drawer.expected_cash", 50_000);

    // Shift 1 ends at 15.00, even while nobody has closed it yet.
    app.travel_to(store_time(21, 15, 30));
    take(&app, &pemilik, "biaya_toko", 1_000, "Parkir")
        .await
        .assert_invalid(&["amount"]);
    assert_eq!(CashOut::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn cancelling_a_cash_out_puts_the_money_back_in_the_drawer(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift2, 100_000).await?;
    take(&app, &kasir, "biaya_toko", 20_000, "Plastik").await;
    take(&app, &pemilik, "diambil_pemilik", 50_000, "Setor ke bank").await;
    let cash_outs = CashOut::query().order_by(CashOut::id).get().await?;
    let (own, taken_by_pemilik) = (&cash_outs[0], &cash_outs[1]);

    cancel(&app, &kasir, taken_by_pemilik, "Salah catat")
        .await
        .assert_forbidden();
    cancel(&app, &kasir, own, "  ").await.assert_invalid(&["reason"]);
    assert_eq!(shift.expected_cash().await?, 30_000);

    cancel(&app, &kasir, own, "Plastiknya tidak jadi dibeli")
        .await
        .assert_redirect_to(format!("/cash-outs/{}", own.id));

    let own = CashOut::find_or_fail(own.id).await?;
    assert!(own.cancelled_at.is_some());
    assert_eq!(own.cancelled_by, Some(kasir.id));
    assert_eq!(own.cancel_reason.as_deref(), Some("Plastiknya tidak jadi dibeli"));
    assert_eq!(shift.expected_cash().await?, 50_000);
    // A cash out is cancelled once.
    cancel(&app, &kasir, &own, "Lagi").await.assert_invalid(&["reason"]);
    app.get(format!("/cash-outs/{}", own.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("CashOuts/Show")
        .equals("can_cancel", false)
        .equals("cancelling.by", kasir.name.as_str())
        .equals("cancelling.reason", "Plastiknya tidak jadi dibeli");

    cancel(&app, &pemilik, taken_by_pemilik, "Uangnya dikembalikan")
        .await
        .assert_redirect();
    assert_eq!(shift.expected_cash().await?, 100_000);

    Ok(())
}

#[laravel::test]
async fn karyawan_cancel_cash_outs_only_while_that_shift_is_open(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let mut shift = actions::shifts::open(&kasir, ShiftKind::Shift2, 100_000).await?;
    take(&app, &kasir, "biaya_toko", 20_000, "Plastik").await;
    let cash_out = CashOut::query().first_or_fail().await?;

    app.get(format!("/cash-outs/{}", cash_out.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_cancel", true);

    actions::shifts::close(&mut shift, Some(80_000)).await?;
    actions::shifts::open(&kasir, ShiftKind::Shift2, 0).await?;

    app.get(format!("/cash-outs/{}", cash_out.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_cancel", false);
    cancel(&app, &kasir, &cash_out, "Salah catat").await.assert_forbidden();

    cancel(&app, &pemilik, &cash_out, "Salah catat").await.assert_redirect();
    assert_eq!(shift.expected_cash().await?, 100_000);
    let cash_out = CashOut::find_or_fail(cash_out.id).await?;
    assert_eq!(cash_out.cancelled_by, Some(pemilik.id));

    Ok(())
}

#[laravel::test]
async fn karyawan_see_only_the_cash_outs_of_their_own_drawer(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    actions::shifts::open(&kasir, ShiftKind::Shift2, 100_000).await?;
    take(&app, &pemilik, "diambil_pemilik", 50_000, "Setor ke bank").await;
    let cash_out = CashOut::query().first_or_fail().await?;

    app.get(format!("/cash-outs/{}", cash_out.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("cash_out.note", "Setor ke bank")
        .equals("cash_out.user_name", pemilik.name.as_str())
        .equals("can_cancel", false);

    let other = User::factory().on_shift().create().await?;
    app.get(format!("/cash-outs/{}", cash_out.id))
        .acting_as(&other)
        .await
        .assert_forbidden();
    app.get("/cash-outs/create")
        .acting_as(&other)
        .await
        .assert_inertia()
        .has_count("drawer.cash_outs", 0);

    Ok(())
}

async fn take(app: &Application, cashier: &User, kind: &str, amount: u32, note: &str) -> TestResponse {
    app.post("/cash-outs")
        .acting_as(cashier)
        .json(json!({ "kind": kind, "amount": amount, "note": note }))
        .await
}

async fn cancel(app: &Application, user: &User, cash_out: &CashOut, reason: &str) -> TestResponse {
    app.post(format!("/cash-outs/{}/cancellations", cash_out.id))
        .acting_as(user)
        .json(json!({ "reason": reason }))
        .await
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
