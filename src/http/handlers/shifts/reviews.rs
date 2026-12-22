use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::shifts;
use crate::models::{Shift, ShiftPolicy};

#[laravel::input]
#[validate(authorize(ShiftPolicy::review, route("shift")))]
pub struct NewShiftReview {
    /// `false` when pemilik judge the shift made up.
    #[validate(required)]
    is_paid: bool,
}

/// Pemilik looked at a shift whose times came from the cashier PC, and decided whether it's paid.
pub async fn store(mut shift: Shift, Valid(input): Valid<NewShiftReview>) -> laravel::Result<Redirect> {
    update!(shift {
        needs_review: false,
        pay_refused: !input.is_paid,
    })
    .await?;

    let status = if input.is_paid {
        "Shift ini sudah dicek dan ikut dibayar di gaji berikutnya."
    } else {
        "Shift ini tidak akan dibayar."
    };

    Ok(redirect!(shifts::show, &shift).with("status", status))
}
