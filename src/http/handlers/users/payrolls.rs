use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions;
use crate::actions::payrolls::{Adjustment, UnpaidWork};
use crate::http::handlers::payrolls;
use crate::models::{Advance, PayrollPolicy, User, store_now};
use crate::reports::ShiftSummary;

#[laravel::query]
pub struct PayrollFilters {
    last_day: Option<Date>,
}

#[laravel::input]
#[validate(authorize(PayrollPolicy::create, route("user")))]
pub struct NewPayroll {
    #[validate(required)]
    last_day: Date,
    bonus: Option<u32>,
    deduction: Option<u32>,
    /// Off the kasbon. Needs no note, since the kasbon says what it was.
    advance_deduction: Option<u32>,
    #[validate(
        required_with(bonus, deduction).message("Tulis alasan bonus atau potongannya."),
        max_length(255)
    )]
    note: Option<String>,
    /// The amount on the screen when pemilik paid.
    #[validate(required)]
    total: u32,
}

pub async fn create(
    Authenticated(user): Authenticated<User>,
    account: User,
    Query(filters): Query<PayrollFilters>,
) -> laravel::Result<Page> {
    user.authorize(PayrollPolicy::create, &account).await?;

    let last_day = filters.last_day.unwrap_or(store_now()?.date());
    let work = UnpaidWork::until(&account, last_day).await?;

    Ok(inertia::render(
        "Users/Payrolls/Create",
        props! {
            last_day,
            shift_wage => account.shift_wage,
            overtime_wage => account.overtime_wage,
            shift_count => work.shift_count,
            overtime_minutes => work.overtime_minutes,
            wages => work.wages(&account),
            owed_advances => Advance::owed_by(account.id).await?,
            shifts => ShiftSummary::of(work.shifts).await?,
            waiting_shifts => ShiftSummary::of(work.waiting).await?,
            account,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    account: User,
    Valid(input): Valid<NewPayroll>,
) -> laravel::Result<Redirect> {
    let adjustment = Adjustment {
        bonus: input.bonus.unwrap_or(0),
        deduction: input.deduction.unwrap_or(0),
        advance_deduction: input.advance_deduction.unwrap_or(0),
        note: input.note,
    };
    actions::payrolls::pay(&user, &account, input.last_day, adjustment, input.total).await?;

    Ok(redirect!(payrolls::index).with("status", format!("Gaji {} dicatat sudah dibayar.", account.name)))
}
