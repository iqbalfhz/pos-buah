use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::models::{Product, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewStockEntry {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    quantity: u32,
    #[validate(required)]
    cost: u32,
    #[validate(required, max_length(255))]
    supplier_name: String,
}

pub async fn create() -> laravel::Result<Page> {
    let products = Product::active_options().await?;

    Ok(inertia::render("StockEntries/Create", props! { products }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewStockEntry>,
) -> laravel::Result<Redirect> {
    actions::stock::receive(
        &user,
        input.product_id,
        input.quantity,
        input.cost,
        &input.supplier_name,
    )
    .await?;

    Ok(redirect!(create).with("status", "Stok masuk dicatat."))
}
