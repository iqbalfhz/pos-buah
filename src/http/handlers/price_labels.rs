use std::collections::HashSet;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{PriceChange, Product, ProductPolicy, Settings, User, store_now};
use crate::reports::StoreDays;

/// A product's saved prices, and whether they changed today so its label needs printing again.
#[derive(Serialize)]
struct PriceLabel {
    #[serde(flatten)]
    product: Product,
    changed_today: bool,
}

/// Price labels for pemilik to print on the receipt paper.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::manage, ()).await?;

    let changed_today = changed_today().await?;
    let products: Vec<PriceLabel> = Product::active()
        .await?
        .into_iter()
        .map(|product| PriceLabel {
            changed_today: changed_today.contains(&product.id),
            product,
        })
        .collect();

    Ok(inertia::render(
        "PriceLabels/Show",
        props! {
            products,
            paper_width => Settings::current().await?.receipt_paper_width,
        },
    ))
}

/// Products whose prices changed, or that were added, on the store's today.
async fn changed_today() -> laravel::Result<HashSet<u64>> {
    let today = StoreDays::single(store_now()?.date());
    let changes = PriceChange::query()
        .filter(today.include(PriceChange::created_at)?)
        .get()
        .await?;

    Ok(changes.into_iter().map(|change| change.product_id).collect())
}
