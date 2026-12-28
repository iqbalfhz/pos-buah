pub mod cancellations;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions;
use crate::models::{Expense, ExpensePolicy, User, store_now};
use crate::reports::{Period, StoreDays, expenses_paid};

/// Without a date, the page shows the month holding today.
#[laravel::query]
pub struct MonthFilters {
    date: Option<Date>,
}

#[laravel::input]
#[validate(authorize(ExpensePolicy::manage))]
pub struct NewExpense {
    #[validate(
        required.message("Isi jumlah yang dibayar."),
        min_value(1).message("Isi jumlah yang dibayar."),
        max_value(100_000_000).message("Paling banyak Rp100.000.000.")
    )]
    amount: u32,
    #[validate(required.message("Pilih tanggal bayar."))]
    paid_on: Date,
    #[validate(required.message("Tulis untuk apa uangnya."), max_length(255))]
    note: String,
}

/// Costs paid outside the drawer during the month holding the chosen date, the latest first.
pub async fn index(user: Authenticated<User>, Query(filters): Query<MonthFilters>) -> laravel::Result<Page> {
    user.authorize(ExpensePolicy::manage, ()).await?;

    let today = store_now()?.date();
    let date = filters.date.unwrap_or(today);
    let days = StoreDays::around(date, Period::Bulan)?;

    Ok(inertia::render(
        "Expenses/Index",
        props! {
            date,
            days,
            today,
            earliest => Expense::earliest_paid_on(today)?,
            expenses => paid_during(days).await?,
            total => expenses_paid(days).await?,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewExpense>,
) -> laravel::Result<Redirect> {
    let expense = actions::expenses::record(&user, input.paid_on, input.amount, &input.note).await?;

    Ok(month_of(&expense).with("status", "Biaya dicatat."))
}

/// The page listing the month `expense` was paid in.
pub fn month_of(expense: &Expense) -> Redirect {
    redirect!(index).with_query([("date", expense.paid_on.to_string())])
}

async fn paid_during(days: StoreDays) -> laravel::Result<Vec<Expense>> {
    Expense::query()
        .filter(days.include_day(Expense::paid_on))
        .order_by(Expense::paid_on.desc())
        .order_by(Expense::id.desc())
        .get()
        .await
}
