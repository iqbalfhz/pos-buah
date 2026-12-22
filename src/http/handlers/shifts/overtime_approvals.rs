use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::shifts;
use crate::models::{Shift, ShiftPolicy};

#[laravel::input]
#[validate(authorize(ShiftPolicy::review, route("shift")))]
pub struct NewOvertimeApproval {
    /// `false` when pemilik reject the overtime.
    #[validate(required)]
    is_approved: bool,
}

/// Pemilik decided whether the overtime past 22.00 is paid. The shift itself is paid either way.
pub async fn store(mut shift: Shift, Valid(input): Valid<NewOvertimeApproval>) -> laravel::Result<Redirect> {
    if !shift.overtime_minutes()?.is_some_and(|minutes| minutes > 0) {
        invalid!(is_approved => "Shift ini tidak punya lembur.");
    }

    update!(shift {
        overtime_approved: Some(input.is_approved),
    })
    .await?;

    let status = if input.is_approved {
        "Lembur disetujui dan ikut dibayar di gaji berikutnya."
    } else {
        "Lembur ditolak. Upah shift-nya tetap dibayar."
    };

    Ok(redirect!(shifts::show, &shift).with("status", status))
}
