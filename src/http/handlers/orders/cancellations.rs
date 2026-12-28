use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::orders;
use crate::models::{DepositOutcome, Order, OrderPolicy, User};

#[laravel::input]
#[validate(authorize(OrderPolicy::cancel))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
    /// Only for an order with a deposit.
    deposit_outcome: Option<DepositOutcome>,
    /// Only for a deposit paid back.
    from_drawer: Option<bool>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    order: Order,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    actions::orders::cancel(&user, &order, &input.reason, input.deposit_outcome, input.from_drawer).await?;

    Ok(redirect!(orders::show, &order).with("status", "Pesanan dibatalkan."))
}
