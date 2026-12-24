use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::stock_losses;
use crate::models::{StockLossPolicy, StockMovement, User};

#[laravel::input]
#[validate(authorize(StockLossPolicy::cancel, route("stock_loss")))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    let loss = StockMovement::stock_loss(id).await?;

    actions::stock::cancel_discard(&user, &loss, &input.reason).await?;

    Ok(redirect!(stock_losses::show, loss.id).with("status", "Buah terbuang dibatalkan dan stoknya kembali."))
}
