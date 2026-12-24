use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::packings;
use crate::models::{PackingPolicy, StockMovement, User};

#[laravel::input]
#[validate(authorize(PackingPolicy::cancel, route("packing")))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    let packing = StockMovement::packing(id).await?;

    actions::stock::cancel_packing(&user, &packing, &input.reason).await?;

    Ok(redirect!(packings::show, packing.id)
        .with("status", "Packing dibatalkan. Buahnya kembali dan paketnya ditarik."))
}
