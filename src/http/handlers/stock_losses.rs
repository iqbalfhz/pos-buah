use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::models::{Product, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewStockLoss {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    quantity: u32,
    #[validate(required, one_of(["busuk", "rusak", "susut"]))]
    reason: String,
}

pub async fn create() -> laravel::Result<Page> {
    let products = Product::active_options().await?;

    Ok(inertia::render("StockLosses/Create", props! { products }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewStockLoss>,
) -> laravel::Result<Redirect> {
    actions::stock::discard(&user, input.product_id, input.quantity, &input.reason).await?;

    Ok(redirect!(create).with("status", "Buah terbuang dicatat."))
}
