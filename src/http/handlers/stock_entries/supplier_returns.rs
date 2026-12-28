pub mod cancellations;

use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::stock_entries;
use crate::models::{StockMovement, SupplierPolicy, User};

#[laravel::input]
#[validate(authorize(SupplierPolicy::manage))]
pub struct NewSupplierReturn {
    #[validate(
        required.message("Isi jumlah yang diretur."),
        min_value(1).message("Isi jumlah yang diretur.")
    )]
    quantity: u32,
    #[validate(required.message("Tulis alasan retur."), max_length(255))]
    reason: String,
    /// Only for paid stock: whether the money comes back into the running drawer.
    to_drawer: Option<bool>,
}

/// `{stock_entry}` names a stock movement, which route model binding would look for as `{stock_movement}`.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<NewSupplierReturn>,
) -> laravel::Result<Redirect> {
    let entry = StockMovement::stock_entry(id).await?;

    actions::stock::return_to_supplier(&user, &entry, input.quantity, &input.reason, input.to_drawer).await?;

    Ok(redirect!(stock_entries::show, entry.id).with("status", "Retur ke pemasok dicatat."))
}
