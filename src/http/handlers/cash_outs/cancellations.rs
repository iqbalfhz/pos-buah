use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::cash_outs;
use crate::models::{CashOut, CashOutPolicy, User};

#[laravel::input]
#[validate(authorize(CashOutPolicy::cancel, route("cash_out")))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    cash_out: CashOut,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    actions::cash_outs::cancel(&user, &cash_out, &input.reason).await?;

    Ok(redirect!(cash_outs::show, &cash_out)
        .with("status", "Kas keluar dibatalkan, uangnya dihitung ada di laci lagi."))
}
