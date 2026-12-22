use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Product, ProductPolicy, User, store_now};
use crate::reports::{PeriodFilters, StockCard, StoreDays};

/// The product's stock card for a day, week, or month.
pub async fn index(
    user: Authenticated<User>,
    product: Product,
    Query(filters): Query<PeriodFilters>,
) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::manage, ()).await?;

    let date = match filters.date {
        Some(date) => date,
        None => store_now()?.date(),
    };
    let days = StoreDays::around(date, filters.period)?;
    let card = StockCard::of(&product, days).await?;

    Ok(inertia::render(
        "Products/StockMovements/Index",
        props! { product, period => filters.period, date, days, card },
    ))
}
