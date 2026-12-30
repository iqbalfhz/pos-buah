use laravel::Enum;
use laravel::auth::policy;
use laravel::db::{self, Builder};
use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{PaymentMethod, Sale, SellBy, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DepositOutcome {
    /// Paid back to whoever ordered.
    Dikembalikan,
    /// Kept by the store, so it adds to profit.
    Hangus,
}

/// Fruit or paket ordered ahead, often with a deposit (DP). It is sold, and takes its stock, when
/// picked up.
#[model]
pub struct Order {
    pub id: u64,
    pub customer_name: String,
    /// Pemilik, and the cashier who took the order, see it. Other karyawan don't need it.
    pub phone: Option<String>,
    /// The day it's picked up, or delivered.
    pub pickup_on: Date,
    pub note: Option<String>,
    /// Brought by the store's courier instead of picked up.
    #[default]
    pub is_delivery: bool,
    /// Where the courier goes. As private as the phone.
    pub delivery_address: Option<String>,
    /// Like "sekitar 10.00". Empty when any time that day will do.
    pub delivery_time: Option<String>,
    pub tax_percent: u32,
    /// Part of the total.
    pub tax: u32,
    /// Priced when ordered, and kept until picked up. The ongkir is part of it.
    pub total: u32,
    /// What delivering it costs the customer, never taxed.
    #[default]
    pub shipping_fee: u32,
    pub deposit: u32,
    /// Cash, QRIS, or transfer. Empty without a deposit.
    pub deposit_method: Option<PaymentMethod>,
    /// The shift whose drawer took a cash deposit.
    pub shift_id: Option<u64>,
    /// Who took the order.
    pub user_id: u64,
    pub cancelled_at: Option<Timestamp>,
    pub cancelled_by: Option<u64>,
    pub cancel_reason: Option<String>,
    /// What became of a cancelled order's deposit. Empty without one.
    pub deposit_outcome: Option<DepositOutcome>,
    /// The shift whose drawer paid a refunded deposit back. Empty when it was paid outside the drawer.
    pub refund_shift_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Keeps the product's name and price as they were when ordered.
#[model]
pub struct OrderItem {
    pub id: u64,
    pub order_id: u64,
    pub product_id: u64,
    pub product_name: String,
    pub sell_by: SellBy,
    pub price: u32,
    pub quantity: u32,
    /// Taken off the whole line, in rupiah.
    pub discount: u32,
    /// What's left after the discount.
    pub subtotal: u32,
}

impl Order {
    /// What is left to pay when it's picked up.
    pub fn rest(&self) -> u32 {
        self.total - self.deposit
    }

    /// The sale it became, unless that sale was voided.
    pub async fn pickup(&self) -> laravel::Result<Option<Sale>> {
        Sale::query()
            .filter(Sale::order_id.eq(self.id))
            .filter(Sale::voided_at.is_null())
            .first()
            .await
    }

    pub async fn items(&self) -> laravel::Result<Vec<OrderItem>> {
        OrderItem::query()
            .filter(OrderItem::order_id.eq(self.id))
            .order_by(OrderItem::id)
            .get()
            .await
    }

    /// Orders neither cancelled nor picked up, the soonest pickup first.
    pub async fn waiting() -> laravel::Result<Vec<Order>> {
        Order::query().scope(Order::waiting_soonest_first).get().await
    }

    /// Waiting orders to be picked up by `today`, or already late.
    pub async fn due(today: Date) -> laravel::Result<Vec<Order>> {
        Order::query()
            .filter(Order::pickup_on.le(today))
            .scope(Order::waiting_soonest_first)
            .get()
            .await
    }

    /// Picked up means sold, so voiding that sale puts the order back to wait.
    fn waiting_soonest_first(query: Builder<Order>) -> Builder<Order> {
        let pickup = Sale::query()
            .filter(Sale::order_id.eq(Order::id))
            .filter(Sale::voided_at.is_null());

        query
            .filter(Order::cancelled_at.is_null())
            .filter(!db::exists(pickup))
            .order_by(Order::pickup_on)
            .order_by(Order::id)
    }

    /// Hides the phone and the address from karyawan who didn't take the order.
    pub fn shown_to(mut self, user: &User) -> Order {
        if !user.is_pemilik() && self.user_id != user.id {
            self.phone = None;
            self.delivery_address = None;
        }

        self
    }
}

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    /// Only pemilik decide whether a deposit goes back or is kept.
    pub fn cancel(user: &User) -> bool {
        user.is_pemilik()
    }
}
