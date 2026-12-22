use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::debt_payments;
use crate::models::{DebtPayment, DebtPaymentPolicy, User};

#[laravel::input]
#[validate(authorize(DebtPaymentPolicy::cancel, route("debt_payment")))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    debt_payment: DebtPayment,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    actions::debt_payments::cancel(&user, &debt_payment, &input.reason).await?;

    Ok(
        redirect!(debt_payments::show, &debt_payment)
            .with("status", "Pembayaran dibatalkan dan sisa utangnya kembali."),
    )
}
