use app::actions;
use app::models::{Expense, STORE_TIMEZONE, User};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn costs_paid_outside_the_drawer_are_listed_by_the_month_they_were_paid(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(28, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;

    pay(&app, &pemilik, 1_500_000, "2026-12-01", "Sewa Desember")
        .await
        .assert_redirect_to("/expenses?date=2026-12-01");
    pay(&app, &pemilik, 350_000, "2026-12-27", "Listrik")
        .await
        .assert_redirect();
    pay(&app, &pemilik, 200_000, "2026-11-30", "Air November")
        .await
        .assert_redirect();
    pay(&app, &pemilik, 100_000, "2026-12-02", "Air Desember")
        .await
        .assert_redirect();
    pay(&app, &pemilik, 50_000, "2026-12-27", "Bensin")
        .await
        .assert_redirect();

    let rent = Expense::query().order_by(Expense::id).first_or_fail().await?;
    assert_eq!(rent.user_id, pemilik.id);
    assert_eq!(rent.paid_on, civil::date(2026, 12, 1));
    assert_eq!((rent.amount, rent.note.as_str()), (1_500_000, "Sewa Desember"));
    assert!(rent.cancelled_at.is_none());

    // By the day paid, the latest first, then the latest noted. November's water bill stays in November.
    app.get("/expenses?date=2026-12-15")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Expenses/Index")
        .equals("date", "2026-12-15")
        .equals("days.first", "2026-12-01")
        .equals("days.last", "2026-12-31")
        .equals("today", "2026-12-28")
        .equals("earliest", "2026-11-27")
        .has_count("expenses", 4)
        .equals("expenses.0.note", "Bensin")
        .equals("expenses.1.note", "Listrik")
        .equals("expenses.1.paid_on", "2026-12-27")
        .equals("expenses.1.amount", 350_000)
        .equals("expenses.2.note", "Air Desember")
        .equals("expenses.3.id", rent.id)
        .equals("total", 1_500_000 + 350_000 + 100_000 + 50_000);
    app.get("/expenses?date=2026-11-01")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("expenses", 1)
        .equals("expenses.0.note", "Air November")
        .equals("total", 200_000);

    // Without a date, the month holding today.
    app.get("/expenses")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("date", "2026-12-28")
        .equals("days.first", "2026-12-01")
        .has_count("expenses", 4);

    Ok(())
}

#[laravel::test]
async fn a_cost_is_paid_today_or_up_to_31_days_back(app: Application) -> laravel::Result<()> {
    // Already the 29th in the store, while still the 28th in UTC.
    app.travel_to(store_time(29, 0, 10));
    let pemilik = User::factory().pemilik().create().await?;

    pay(&app, &pemilik, 50_000, "2026-12-29", "Bensin")
        .await
        .assert_redirect();
    pay(&app, &pemilik, 50_000, "2026-11-28", "Bensin")
        .await
        .assert_redirect();
    for paid_on in ["2026-12-30", "2026-11-27"] {
        pay(&app, &pemilik, 50_000, paid_on, "Bensin")
            .await
            .assert_invalid(&["paid_on"]);
    }
    app.post("/expenses")
        .acting_as(&pemilik)
        .json(json!({ "amount": 50_000, "note": "Bensin" }))
        .await
        .assert_invalid(&["paid_on"]);

    assert_eq!(Expense::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn a_cost_needs_an_amount_and_what_it_was_for(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(28, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;

    for amount in [0, 100_000_001] {
        pay(&app, &pemilik, amount, "2026-12-28", "Listrik")
            .await
            .assert_invalid(&["amount"]);
    }
    for note in ["  ".to_owned(), "a".repeat(256)] {
        pay(&app, &pemilik, 50_000, "2026-12-28", &note)
            .await
            .assert_invalid(&["note"]);
    }
    assert_eq!(Expense::query().count().await?, 0);

    pay(&app, &pemilik, 100_000_000, "2026-12-28", "Renovasi")
        .await
        .assert_redirect();
    assert_eq!(Expense::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn only_pemilik_note_see_and_cancel_costs(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(28, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let expense = actions::expenses::record(&pemilik, civil::date(2026, 12, 28), 50_000, "Bensin").await?;

    app.get("/expenses").acting_as(&kasir).await.assert_forbidden();
    pay(&app, &kasir, 50_000, "2026-12-28", "Bensin")
        .await
        .assert_forbidden();
    cancel(&app, &kasir, &expense, "Salah catat").await.assert_forbidden();

    assert_eq!(Expense::query().count().await?, 1);
    assert!(Expense::find_or_fail(expense.id).await?.cancelled_at.is_none());

    Ok(())
}

#[laravel::test]
async fn a_cost_is_cancelled_once_with_a_reason(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(28, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let expense = actions::expenses::record(&pemilik, civil::date(2026, 12, 27), 350_000, "Listrik").await?;

    cancel(&app, &pemilik, &expense, "  ").await.assert_invalid(&["reason"]);
    cancel(&app, &pemilik, &expense, "Salah jumlah")
        .await
        .assert_redirect_to("/expenses?date=2026-12-27");

    let expense = Expense::find_or_fail(expense.id).await?;
    assert!(expense.cancelled_at.is_some());
    assert_eq!(expense.cancelled_by, Some(pemilik.id));
    assert_eq!(expense.cancel_reason.as_deref(), Some("Salah jumlah"));

    cancel(&app, &pemilik, &expense, "Lagi")
        .await
        .assert_invalid(&["reason"]);

    // It stays on the list, out of the total.
    app.get("/expenses")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("expenses", 1)
        .equals("expenses.0.cancel_reason", "Salah jumlah")
        .equals("total", 0);

    Ok(())
}

async fn pay(app: &Application, user: &User, amount: u32, paid_on: &str, note: &str) -> TestResponse {
    app.post("/expenses")
        .acting_as(user)
        .json(json!({ "amount": amount, "paid_on": paid_on, "note": note }))
        .await
}

async fn cancel(app: &Application, user: &User, expense: &Expense, reason: &str) -> TestResponse {
    app.post(format!("/expenses/{}/cancellations", expense.id))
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
