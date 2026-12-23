use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::stock_entries;
use crate::models::{StockEntryPolicy, StockMovement, User};

#[laravel::input]
#[validate(authorize(StockEntryPolicy::cancel, route("stock_entry")))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    let entry = StockMovement::stock_entry(id).await?;

    actions::stock::cancel_entry(&user, &entry, &input.reason).await?;

    Ok(redirect!(stock_entries::show, entry.id).with("status", "Stok masuk dibatalkan dan stoknya dikurangi lagi."))
}
