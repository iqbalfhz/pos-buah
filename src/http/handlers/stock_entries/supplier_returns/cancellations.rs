use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::stock_entries;
use crate::models::{StockMovement, SupplierPolicy, User};

#[laravel::input]
#[validate(authorize(SupplierPolicy::manage))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((stock_entry_id, id)): Params<(u64, u64)>,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    let supplier_return = StockMovement::supplier_return(stock_entry_id, id).await?;

    actions::stock::cancel_supplier_return(&user, &supplier_return, &input.reason).await?;

    Ok(redirect!(stock_entries::show, stock_entry_id).with("status", "Retur dibatalkan dan buahnya kembali ke stok."))
}
