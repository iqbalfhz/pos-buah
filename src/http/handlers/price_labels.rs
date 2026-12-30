use std::collections::HashSet;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Markdown, PriceChange, Product, ProductPolicy, Settings, User, store_now};
use crate::reports::StoreDays;

/// A product's saved prices with its obral, and whether they changed today so its label needs printing again.
#[derive(Serialize)]
struct PriceLabel {
    #[serde(flatten)]
    product: Product,
    changed_today: bool,
    markdown_price: Option<u32>,
}

/// Price labels for pemilik to print on the receipt paper.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::manage, ()).await?;

    let changed_today = changed_today().await?;
    let markdowns = Markdown::prices().await?;
    let products: Vec<PriceLabel> = Product::active()
        .await?
        .into_iter()
        .map(|product| PriceLabel {
            changed_today: changed_today.contains(&product.id),
            markdown_price: markdowns.get(&product.id).copied(),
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

/// Products whose prices changed, that were added, or whose obral started or ended on the store's today.
async fn changed_today() -> laravel::Result<HashSet<u64>> {
    let today = StoreDays::single(store_now()?.date());
    let changes = PriceChange::query()
        .filter(today.include(PriceChange::created_at)?)
        .get()
        .await?;
    // Obral runs only on the day it was set, so it ends that day too.
    let markdowns = Markdown::query()
        .filter(today.include(Markdown::created_at)?)
        .get()
        .await?;

    Ok(changes
        .into_iter()
        .map(|change| change.product_id)
        .chain(markdowns.into_iter().map(|markdown| markdown.product_id))
        .collect())
}
