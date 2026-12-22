use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::actions::stock::FruitPortion;
use crate::models::{Product, ProductPolicy, User};

#[laravel::input]
#[validate(authorize(ProductPolicy::pack))]
pub struct NewPacking {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    quantity: u32,
    /// Each fruit costs a few queries, like the lines of a sale.
    #[validate(required, max_items(20).message("Satu packing paling banyak 20 buah."))]
    fruits: Vec<PackedFruit>,
}

#[laravel::input]
pub struct PackedFruit {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    grams: u32,
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::pack, ()).await?;

    let products = Product::active_options().await?;

    Ok(inertia::render("Packings/Create", props! { products }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewPacking>,
) -> laravel::Result<Redirect> {
    let fruits: Vec<FruitPortion> = input
        .fruits
        .iter()
        .map(|fruit| FruitPortion {
            product_id: fruit.product_id,
            grams: fruit.grams,
        })
        .collect();

    actions::stock::pack(&user, input.product_id, input.quantity, &fruits).await?;

    Ok(redirect!(create).with("status", "Packing dicatat."))
}
