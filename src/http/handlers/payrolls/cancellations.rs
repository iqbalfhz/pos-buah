use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::payrolls;
use crate::models::{Payroll, PayrollPolicy, User};

#[laravel::input]
#[validate(authorize(PayrollPolicy::cancel, route("payroll")))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    payroll: Payroll,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    actions::payrolls::cancel(&user, &payroll, &input.reason).await?;

    Ok(redirect!(payrolls::show, &payroll).with("status", "Gaji dibatalkan. Shift-nya kembali belum dibayar."))
}
