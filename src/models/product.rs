use laravel::Enum;
use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SellBy {
    Berat,
    Paket,
}

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn manage(user: &User) -> bool {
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
