use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{ProductPolicy, Settings, User, store_now};
use crate::reports::ShoppingGroup;

const DEFAULT_DAYS: u32 = 2;

#[laravel::query]
pub struct ShoppingFilters {
    /// How long the fruit bought should last: 1 to 7 days, since fruit doesn't keep much longer than a
    /// week. Anything else falls back to the default.
    #[default = DEFAULT_DAYS]
    #[validate(min_value(1), max_value(7))]
    days: u32,
}

/// What pemilik should buy, by supplier, for the stock to last the days picked.
pub async fn show(user: Authenticated<User>, Query(filters): Query<ShoppingFilters>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::manage, ()).await?;

    Ok(inertia::render(
        "ShoppingList/Show",
        props! {
            days => filters.days,
            groups => ShoppingGroup::lasting(filters.days, store_now()?.date()).await?,
            paper_width => Settings::current().await?.receipt_paper_width,
        },
    ))
}
