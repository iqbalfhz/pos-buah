pub mod cancellations;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::actions::stock::FruitPortion;
use crate::http::handlers::Cancelling;
use crate::models::{PackingPolicy, Product, ProductPolicy, StockMovement, User, store_now};
use crate::reports::{Packing, StoreDays};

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

/// The form, under today's packings.
pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::pack, ()).await?;

    let products = Product::active_options().await?;
    let packings = Packing::during(StoreDays::single(store_now()?.date())).await?;

    Ok(inertia::render("Packings/Create", props! { products, packings }))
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

/// `{packing}` names the paket's stock movement, which route model binding would look for as
/// `{stock_movement}`.
pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::pack, ()).await?;
    let packing = StockMovement::packing(id).await?;

    let cancelling = Cancelling::of(packing.cancelled_by, packing.cancel_reason.as_deref()).await?;
    let can_cancel = packing.cancelled_at.is_none() && user.can(PackingPolicy::cancel, &packing).await?;

    Ok(inertia::render(
        "Packings/Show",
        props! {
            packing => Packing::of(&packing).await?,
            cancelling,
            can_cancel,
        },
    ))
}
