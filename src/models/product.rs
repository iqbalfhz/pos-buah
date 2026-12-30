use std::collections::HashMap;

use laravel::Enum;
use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

pub const GRAMS_PER_KG: i64 = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SellBy {
    Berat,
    Paket,
}

impl SellBy {
    /// Stock units in one priced unit: grams per kg, or one paket.
    fn units_per_price(self) -> i64 {
        match self {
            SellBy::Berat => GRAMS_PER_KG,
            SellBy::Paket => 1,
        }
    }

    /// `price` per kg or paket times `quantity`, dropping fractions of a rupiah.
    pub fn full_price(self, price: u32, quantity: u32) -> u64 {
        u64::from(price) * u64::from(quantity) / self.units_per_price().unsigned_abs()
    }

    /// Rupiah value of `quantity` stock units at `unit_cost` per kg or paket.
    pub fn cost_of(self, unit_cost: u32, quantity: u32) -> i64 {
        divide_rounded(i64::from(unit_cost) * i64::from(quantity), self.units_per_price())
    }

    /// Like "1,25 kg" or "3 paket", for a `quantity` that isn't negative.
    pub fn describe(self, quantity: i64) -> String {
        match self {
            SellBy::Berat => format!("{} kg", kilograms(quantity)),
            SellBy::Paket => format!("{quantity} paket"),
        }
    }
}

/// Like "1,25", with the comma Indonesians write decimals with.
fn kilograms(grams: i64) -> String {
    let whole = grams / GRAMS_PER_KG;
    let rest = grams % GRAMS_PER_KG;
    if rest == 0 {
        return whole.to_string();
    }

    let decimals = format!("{rest:03}");
    format!("{whole},{}", decimals.trim_end_matches('0'))
}

/// The few fields a form needs to pick a product, without its prices or cost.
#[derive(Serialize)]
pub struct ProductOption {
    pub id: u64,
    pub name: String,
    pub sell_by: SellBy,
}

/// What the cashier screen needs to price a sale, without the product's cost.
#[derive(Serialize)]
pub struct CashierProduct {
    pub id: u64,
    pub name: String,
    pub code: Option<u16>,
    pub sell_by: SellBy,
    pub price: u32,
    pub wholesale_price: Option<u32>,
    pub wholesale_min_gram: Option<u32>,
    /// Today's obral, where this screen sells at it.
    pub markdown_price: Option<u32>,
}

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    /// Up to four digits typed at the cashier to add the product. Kept while it is off sale, so its labels never
    /// point at another fruit.
    pub code: Option<u16>,
    pub sell_by: SellBy,
    pub price: u32,
    pub wholesale_price: Option<u32>,
    pub wholesale_min_gram: Option<u32>,
    #[default]
    pub stock: i64,
    #[default]
    pub avg_cost: u32,
    #[default]
    pub is_active: bool,
    /// Store days the fruit stays fresh. Stock this old is a reminder for pemilik.
    pub shelf_life_days: Option<u32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Product {
    pub async fn active_options() -> laravel::Result<Vec<ProductOption>> {
        let products = Product::active().await?;

        Ok(products
            .into_iter()
            .map(|product| ProductOption {
                id: product.id,
                name: product.name,
                sell_by: product.sell_by,
            })
            .collect())
    }

    /// `markdowns` are the obral prices this screen sells at, by product.
    pub async fn for_cashier(markdowns: &HashMap<u64, u32>) -> laravel::Result<Vec<CashierProduct>> {
        let products = Product::active().await?;

        Ok(products
            .into_iter()
            .map(|product| CashierProduct {
                markdown_price: markdowns.get(&product.id).copied(),
                id: product.id,
                code: product.code,
                name: product.name,
                sell_by: product.sell_by,
                price: product.price,
                wholesale_price: product.wholesale_price,
                wholesale_min_gram: product.wholesale_min_gram,
            })
            .collect())
    }

    pub async fn active() -> laravel::Result<Vec<Product>> {
        Product::query()
            .filter(Product::is_active.eq(true))
            .order_by(Product::name)
            .get()
            .await
    }

    /// Rupiah value of `quantity` stock units at the average cost.
    pub fn cost_of(&self, quantity: u32) -> i64 {
        self.sell_by.cost_of(self.avg_cost, quantity)
    }

    /// What `cost` rupiah for `quantity` stock units comes to per kg or paket.
    pub fn unit_cost_of(&self, cost: i64, quantity: i64) -> i64 {
        divide_rounded(cost * self.sell_by.units_per_price(), quantity)
    }

    /// Average cost per priced unit once `quantity` units worth `cost` rupiah arrive, or `None`
    /// when it doesn't fit the column. Stock at or below zero has no value to average with, so
    /// the arriving stock sets the cost alone.
    pub fn average_cost_after(&self, quantity: u32, cost: i64) -> Option<u32> {
        let quantity = i64::from(quantity);
        let new_value = cost * self.sell_by.units_per_price();

        let (value, stock) = if self.stock > 0 {
            (i64::from(self.avg_cost) * self.stock + new_value, self.stock + quantity)
        } else {
            (new_value, quantity)
        };

        u32::try_from(divide_rounded(value, stock)).ok()
    }

    /// Average cost per priced unit once `quantity` units bought for `cost` rupiah go back to the
    /// supplier, as if never bought. Stock left at or below zero, or worth less than nothing, has
    /// no value to average, so the cost stays.
    pub fn average_cost_after_returning(&self, quantity: u32, cost: i64) -> u32 {
        let stock = self.stock - i64::from(quantity);
        let value = i64::from(self.avg_cost) * self.stock - cost * self.sell_by.units_per_price();
        if stock <= 0 || value < 0 {
            return self.avg_cost;
        }

        u32::try_from(divide_rounded(value, stock)).unwrap_or(self.avg_cost)
    }

    /// Price per kg or paket. Wholesale applies once one sale holds its minimum weight of this fruit.
    pub fn price_for(&self, quantity_in_sale: i64) -> u32 {
        match (self.wholesale_price, self.wholesale_min_gram) {
            (Some(wholesale_price), Some(min_gram)) if quantity_in_sale >= i64::from(min_gram) => wholesale_price,
            _ => self.price,
        }
    }

    pub fn full_price(&self, price: u32, quantity: u32) -> u64 {
        self.sell_by.full_price(price, quantity)
    }
}

/// Divides two non-negative numbers, rounding halves up.
pub(super) fn divide_rounded(numerator: i64, denominator: i64) -> i64 {
    (numerator + denominator / 2) / denominator
}

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_pemilik()
    }

    pub fn pack(user: &User) -> bool {
        user.is_pemilik()
    }

    /// A stock count changes profit, so only pemilik record one.
    pub fn count_stock(user: &User) -> bool {
        user.is_pemilik()
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.unique().word(),
            sell_by: SellBy::Berat,
            price: fake.number(10_000_u32..=60_000),
        })
    }

    pub fn paket(self) -> Self {
        self.state(|product, _| product.sell_by(SellBy::Paket))
    }

    pub fn inactive(self) -> Self {
        self.state(|product, _| product.is_active(false))
    }
}
