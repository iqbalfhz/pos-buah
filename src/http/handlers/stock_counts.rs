use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::actions::stock::{CountOutcome, StockCount};
use crate::models::{Product, ProductPolicy, User};

#[laravel::input]
#[validate(authorize(ProductPolicy::count_stock))]
pub struct NewStockCount {
    /// Every active product, with `counted` blank where it wasn't weighed.
    #[validate(required)]
    counts: Vec<NewCount>,
}

#[laravel::input]
pub struct NewCount {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    /// The stock the page showed, to notice sales made while weighing.
    #[validate(required)]
    recorded: i64,
    counted: Option<u32>,
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::count_stock, ()).await?;

    Ok(inertia::render(
        "StockCounts/Create",
        props! { products => Product::active().await? },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewStockCount>,
) -> laravel::Result<Redirect> {
    let counts: Vec<StockCount> = input
        .counts
        .iter()
        .filter_map(|count| {
            Some(StockCount {
                product_id: count.product_id,
                recorded: count.recorded,
                counted: count.counted?,
            })
        })
        .collect();
    if counts.is_empty() {
        invalid!(counts => "Isi hasil timbang minimal satu produk.");
    }

    let outcome = actions::stock::count(&user, &counts).await?;
    if !outcome.recount.is_empty() {
        inertia::flash("recount", &outcome.recount)?;
    }

    Ok(redirect!(create).with("status", summary(&outcome)))
}

/// Like "Stok opname disimpan: 2 produk berubah, 1 cocok."
fn summary(outcome: &CountOutcome) -> String {
    let saved = format!(
        "Stok opname disimpan: {} produk berubah, {} cocok.",
        outcome.changed, outcome.matched
    );
    if outcome.recount.is_empty() {
        return saved;
    }

    format!(
        "{saved} {} produk belum disimpan karena stoknya berubah saat ditimbang. Timbang ulang yang ditandai.",
        outcome.recount.len()
    )
}
