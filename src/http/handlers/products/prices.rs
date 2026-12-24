use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{PriceChange, Product, ProductPolicy, User};

/// A price change with the name of who made it.
#[derive(Serialize)]
struct ListedPriceChange {
    #[serde(flatten)]
    change: PriceChange,
    by: String,
}

/// How the product's prices changed, newest first.
pub async fn index(user: Authenticated<User>, product: Product) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::manage, ()).await?;

    let changes = PriceChange::query()
        .filter(PriceChange::product_id.eq(product.id))
        .order_by(PriceChange::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Products/Prices/Index",
        props! { product, changes => with_names(changes).await? },
    ))
}

async fn with_names(changes: Vec<PriceChange>) -> laravel::Result<Vec<ListedPriceChange>> {
    let user_ids: Vec<u64> = changes.iter().map(|change| change.user_id).collect();
    let users = User::query().filter(User::id.is_in(&user_ids)).get().await?;
    let names: HashMap<u64, String> = users.into_iter().map(|user| (user.id, user.name)).collect();

    Ok(changes
        .into_iter()
        .map(|change| ListedPriceChange {
            by: names[&change.user_id].clone(),
            change,
        })
        .collect())
}
