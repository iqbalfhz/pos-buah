use laravel::model::{create, model};
use laravel::time::Timestamp;

use crate::models::change_log::{Changes, or_empty, rupiah, weight};
use crate::models::{Product, User};

/// Prices pemilik gave a product, next to the ones it had before.
#[model]
pub struct PriceChange {
    pub id: u64,
    pub product_id: u64,
    pub user_id: u64,
    /// Empty when the product was just added with this price.
    pub previous_price: Option<u32>,
    pub previous_wholesale_price: Option<u32>,
    pub previous_wholesale_min_gram: Option<u32>,
    pub price: u32,
    pub wholesale_price: Option<u32>,
    pub wholesale_min_gram: Option<u32>,
    /// The product's average cost when its prices changed.
    pub avg_cost: u32,
    pub created_at: Timestamp,
}

impl PriceChange {
    /// Notes the prices `product` has now, unless they're the ones it had as `previous`. A product
    /// that was just added has no `previous`.
    pub async fn record(user: &User, product: &Product, previous: Option<&Product>) -> laravel::Result<()> {
        if previous.is_some_and(|previous| prices_of(previous) == prices_of(product)) {
            return Ok(());
        }

        create!(PriceChange {
            product_id: product.id,
            user_id: user.id,
            previous_price: previous.map(|previous| previous.price),
            previous_wholesale_price: previous.and_then(|previous| previous.wholesale_price),
            previous_wholesale_min_gram: previous.and_then(|previous| previous.wholesale_min_gram),
            price: product.price,
            wholesale_price: product.wholesale_price,
            wholesale_min_gram: product.wholesale_min_gram,
            avg_cost: product.avg_cost,
        })
        .await?;

        Ok(())
    }

    /// Like "Harga eceran: Rp25.000 → Rp27.000", for each price that changed.
    pub fn changes(&self) -> Vec<String> {
        let mut changes = Changes::default();
        changes.field(
            "Harga eceran",
            or_empty(self.previous_price, rupiah),
            rupiah(self.price),
        );
        changes.field(
            "Harga grosir",
            or_empty(self.previous_wholesale_price, rupiah),
            or_empty(self.wholesale_price, rupiah),
        );
        changes.field(
            "Grosir mulai",
            or_empty(self.previous_wholesale_min_gram, weight),
            or_empty(self.wholesale_min_gram, weight),
        );

        changes.into_lines()
    }
}

fn prices_of(product: &Product) -> (u32, Option<u32>, Option<u32>) {
    (product.price, product.wholesale_price, product.wholesale_min_gram)
}
