use std::slice;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Product, ProductPolicy, User, store_now};
use crate::reports::{PeriodFilters, StockAge, StockCard, StoreDays};

/// The product's stock card for a day, week, or month.
pub async fn index(
    user: Authenticated<User>,
    product: Product,
    Query(filters): Query<PeriodFilters>,
) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::manage, ()).await?;

    let today = store_now()?.date();
    let date = filters.date.unwrap_or(today);
    let days = StoreDays::around(date, filters.period)?;
    let card = StockCard::of(&product, days).await?;
    let stock_age = StockAge::of(slice::from_ref(&product), today)
        .await?
        .remove(&product.id);

    Ok(inertia::render(
        "Products/StockMovements/Index",
        props! { product, period => filters.period, date, days, card, stock_age },
    ))
}
