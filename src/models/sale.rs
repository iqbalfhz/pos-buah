use laravel::Enum;
use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{SellBy, User};

const TOTAL_ROUNDING: u64 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Cash,
    Qris,
    Transfer,
}

#[model]
pub struct Sale {
    pub id: u64,
    pub number: String,
    pub shift_id: u64,
    pub user_id: u64,
    pub total: u32,
    pub payment_method: PaymentMethod,
    pub paid_amount: u32,
    pub change_amount: u32,
    #[default]
    pub is_offline: bool,
    #[default]
    pub needs_review: bool,
    pub voided_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Keeps the product's name, price, and cost as they were when sold, so later changes leave old sales alone.
#[model]
pub struct SaleItem {
    pub id: u64,
    pub sale_id: u64,
    pub product_id: u64,
    pub product_name: String,
    pub sell_by: SellBy,
    pub price: u32,
    /// The product's average cost per kg or paket at the time of sale.
    pub cost: u32,
    pub quantity: u32,
    pub subtotal: u32,
}

pub struct SalePolicy;

#[policy]
impl SalePolicy {
    pub fn view(user: &User, sale: &Sale) -> bool {
        user.id == sale.user_id || user.is_pemilik()
    }
}

/// Rounds a sale's total to the nearest Rp500, with exactly halfway rounding down.
pub fn round_total(amount: u64) -> u64 {
    let remainder = amount % TOTAL_ROUNDING;

    if remainder > TOTAL_ROUNDING / 2 {
        amount - remainder + TOTAL_ROUNDING
    } else {
        amount - remainder
    }
}
