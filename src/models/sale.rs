use laravel::Enum;
use laravel::auth::policy;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Customer, SellBy, Shift, User};

const TOTAL_ROUNDING: u64 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Cash,
    Qris,
    Transfer,
    /// Paid later by a customer pemilik know. Only online, because the limit is checked here.
    Bon,
}

#[model]
pub struct Sale {
    pub id: u64,
    /// Made by the cashier's browser, so a sale that arrives twice is saved once. Older sales have none.
    #[serde(skip)]
    pub uuid: Option<Uuid>,
    pub number: String,
    pub shift_id: u64,
    pub user_id: u64,
    pub tax_percent: u32,
    /// Part of the total.
    pub tax: u32,
    pub total: u32,
    pub payment_method: PaymentMethod,
    pub paid_amount: u32,
    pub change_amount: u32,
    /// Paid in cash when the rest went by QRIS or transfer (bayar campuran). Zero otherwise.
    #[default]
    pub cash_part: u32,
    /// Who owes a bon sale.
    pub customer_id: Option<u64>,
    /// What that customer owed once this sale was added, as the receipt prints it.
    pub customer_debt: Option<u32>,
    #[default]
    pub is_offline: bool,
    #[default]
    pub needs_review: bool,
    /// What the server's own prices made of an offline sale's total.
    pub recalculated_total: Option<u32>,
    /// The order this sale picked up.
    pub order_id: Option<u64>,
    /// Part of the total paid earlier, as the order's deposit, so it isn't money in today.
    #[default]
    pub deposit: u32,
    /// The delivered order's ongkir. Part of the total, and of the profit, but no fruit sold.
    #[default]
    pub shipping_fee: u32,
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
    /// The product's average cost per kg or paket at the time of sale. Karyawan open receipts, so
    /// it never reaches the browser.
    #[serde(skip)]
    pub cost: u32,
    pub quantity: u32,
    /// Taken off the whole line, in rupiah.
    pub discount: u32,
    /// The line's share of the potongan per struk, taken off after its own discount.
    #[default]
    pub cart_discount: u32,
    /// What's left after both.
    pub subtotal: u32,
    /// Sold at an obral price rather than the usual one.
    #[default]
    pub is_markdown: bool,
}

/// Fruit a customer brought back from a sale, and the money that went back with it.
#[model]
pub struct SaleReturn {
    pub id: u64,
    pub sale_id: u64,
    pub user_id: u64,
    /// The shift whose drawer paid cash back. Empty when it came from outside the drawer, or wasn't cash.
    pub shift_id: Option<u64>,
    /// Paid back the way the sale was paid. For a bon, it comes off what the customer owes.
    pub refund: u32,
    /// Part of the refund.
    pub tax: u32,
    pub reason: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Part of a sale's line that came back. The sale item keeps its name and price.
#[model]
pub struct SaleReturnItem {
    pub id: u64,
    pub sale_return_id: u64,
    pub sale_item_id: u64,
    pub quantity: u32,
    /// What the line's subtotal dropped by.
    pub subtotal: u32,
    /// Value of the stock that came back, at the cost it left with. Never reaches the browser.
    #[serde(skip)]
    pub cost: i64,
    /// Thrown away rather than put back in stock.
    pub discarded: bool,
}

impl Sale {
    /// Returns pay cash back when any of the sale was paid in cash, even past the cash part.
    pub fn refunds_in_cash(&self) -> bool {
        self.payment_method == PaymentMethod::Cash || self.cash_part > 0
    }

    /// Who owes this sale, when it is a bon.
    pub async fn customer(&self) -> laravel::Result<Option<Customer>> {
        let Some(customer_id) = self.customer_id else {
            return Ok(None);
        };

        Ok(Some(Customer::find_or_fail(customer_id).await?))
    }

    /// In the order they were rung up.
    pub async fn items(&self) -> laravel::Result<Vec<SaleItem>> {
        SaleItem::query()
            .filter(SaleItem::sale_id.eq(self.id))
            .order_by(SaleItem::id)
            .get()
            .await
    }

    /// Oldest first.
    pub async fn returns(&self) -> laravel::Result<Vec<SaleReturn>> {
        SaleReturn::query()
            .filter(SaleReturn::sale_id.eq(self.id))
            .order_by(SaleReturn::id)
            .get()
            .await
    }
}

impl SaleItem {
    /// What `quantity` of this line comes to, with its share of the line's discount and potongan taken off.
    pub fn subtotal_of(&self, quantity: u32) -> u64 {
        let discounts = u64::from(self.discount) + u64::from(self.cart_discount);
        let discount = discounts * u64::from(quantity) / u64::from(self.quantity);

        self.sell_by.full_price(self.price, quantity).saturating_sub(discount)
    }

    /// Value of `quantity` of this line's stock, at the cost it left with.
    pub fn cost_of(&self, quantity: u32) -> i64 {
        self.sell_by.cost_of(self.cost, quantity)
    }
}

pub struct SalePolicy;

#[policy]
impl SalePolicy {
    pub fn view(user: &User, sale: &Sale) -> bool {
        user.id == sale.user_id || user.is_pemilik()
    }

    /// Karyawan void sales only while that shift is still open, so its drawer count stays right.
    pub async fn void(user: &User, sale: &Sale) -> laravel::Result<bool> {
        if user.is_pemilik() {
            return Ok(true);
        }

        let open_shift = Shift::open_for(user).await?;

        Ok(open_shift.is_some_and(|shift| shift.id == sale.shift_id))
    }

    /// Fruit comes back on the terms a sale is voided.
    pub async fn refund(user: &User, sale: &Sale) -> laravel::Result<bool> {
        SalePolicy::void(user, sale).await
    }

    pub fn review(user: &User) -> bool {
        user.is_pemilik()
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
