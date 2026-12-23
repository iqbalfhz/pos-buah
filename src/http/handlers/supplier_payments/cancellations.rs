use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::supplier_payments;
use crate::models::{SupplierPayment, SupplierPolicy, User};

#[laravel::input]
#[validate(authorize(SupplierPolicy::manage))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    supplier_payment: SupplierPayment,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    actions::supplier_payments::cancel(&user, &supplier_payment, &input.reason).await?;

    Ok(redirect!(supplier_payments::show, &supplier_payment)
        .with("status", "Pembayaran dibatalkan dan utangnya kembali."))
}
