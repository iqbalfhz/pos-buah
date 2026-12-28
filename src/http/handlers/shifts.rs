pub mod overtime_approvals;
pub mod reviews;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::http::handlers::{dashboard, sales};
use crate::models::{Shift, ShiftKind, ShiftPolicy, User, store_now};

#[laravel::input]
#[validate(authenticated)]
pub struct NewShift {
    #[validate(required)]
    kind: ShiftKind,
    #[validate(required)]
    opening_cash: u32,
}

#[laravel::input]
#[validate(authorize(ShiftPolicy::close, route))]
pub struct ShiftClosing {
    #[validate(required)]
    counted_cash: u32,
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if Shift::open_for(&user).await?.is_some() {
        return Ok(redirect!(dashboard::show).into_response());
    }

    let kinds = ShiftKind::choices_for(&user, &store_now()?);

    Ok(inertia::render("Shifts/Create", props! { kinds }).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewShift>,
) -> laravel::Result<Redirect> {
    if Shift::open_for(&user).await?.is_some() {
        return Ok(redirect!(dashboard::show));
    }

    if !ShiftKind::choices_for(&user, &store_now()?).contains(&input.kind) {
        invalid!(kind => "Shift ini tidak bisa dipilih sekarang. Muat ulang halaman, lalu pilih lagi.");
    }

    actions::shifts::open(&user, input.kind, input.opening_cash).await?;

    Ok(redirect!(sales::create).with("status", "Shift dibuka."))
}

pub async fn show(user: Authenticated<User>, shift: Shift) -> laravel::Result<Page> {
    user.authorize(ShiftPolicy::view, &shift).await?;

    let expected_cash = shift.expected_cash().await?;
    let cash_difference = shift.cash_difference(expected_cash);
    let cash_taken_out = shift.cash_taken_out().await?;
    let paid_to_suppliers = shift.paid_to_suppliers().await?;
    let refunded_deposits = shift.refunded_deposits().await?;
    let refunded_returns = shift.refunded_returns().await?;
    let refunded_by_suppliers = shift.refunded_by_suppliers().await?;
    let cashier = User::find_or_fail(shift.user_id).await?;
    let overtime_minutes = shift.overtime_minutes()?;
    let may_review = user.can(ShiftPolicy::review, &shift).await?;
    let can_review = may_review && (shift.needs_review || shift.pay_refused);
    let overtime_rejected = shift.overtime_approved == Some(false) && !shift.pay_refused;
    let can_review_overtime = may_review && (shift.overtime_waits(&cashier)? || overtime_rejected);

    // Not `shift`, which every page shares as the user's open shift.
    Ok(inertia::render(
        "Shifts/Show",
        props! {
            shown_shift => shift,
            expected_cash,
            cash_taken_out,
            paid_to_suppliers,
            refunded_deposits,
            refunded_returns,
            refunded_by_suppliers,
            cash_difference,
            cashier => cashier.name,
            overtime_minutes,
            can_review,
            can_review_overtime,
        },
    ))
}

pub async fn edit(user: Authenticated<User>, shift: Shift) -> laravel::Result<Page> {
    user.authorize(ShiftPolicy::close, &shift).await?;

    Ok(inertia::render("Shifts/Edit", props! { closing_shift => shift }))
}

pub async fn update(mut shift: Shift, Valid(input): Valid<ShiftClosing>) -> laravel::Result<Redirect> {
    actions::shifts::close(&mut shift, Some(input.counted_cash)).await?;

    Ok(redirect!(show, &shift).with("status", "Shift ditutup."))
}
