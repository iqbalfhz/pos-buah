use laravel::Enum;
use laravel::auth::policy;
use laravel::db::Condition;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{DebtPayment, Order, PaymentMethod, Sale, User};

const BANK_METHODS: [PaymentMethod; 2] = [PaymentMethod::Qris, PaymentMethod::Transfer];

/// Where QRIS or transfer money came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentKind {
    Sale,
    /// An order's DP.
    Deposit,
    DebtPayment,
}

impl PaymentKind {
    /// Rows of this kind that brought QRIS or transfer money to the account. A cancelled order's DP still
    /// came, and a pickup its DP paid in full brought nothing.
    pub fn bank_money(self) -> Condition {
        match self {
            PaymentKind::Sale => {
                Sale::payment_method.is_in(BANK_METHODS) & Sale::voided_at.is_null() & Sale::total.gt(Sale::deposit)
            }
            PaymentKind::Deposit => Order::deposit_method.is_in(BANK_METHODS),
            PaymentKind::DebtPayment => {
                DebtPayment::payment_method.is_in(BANK_METHODS) & DebtPayment::cancelled_at.is_null()
            }
        }
    }

    pub async fn brought_bank_money(self, id: u64) -> laravel::Result<bool> {
        match self {
            PaymentKind::Sale => {
                Sale::query()
                    .filter(Sale::id.eq(id))
                    .filter(self.bank_money())
                    .exists()
                    .await
            }
            PaymentKind::Deposit => {
                Order::query()
                    .filter(Order::id.eq(id))
                    .filter(self.bank_money())
                    .exists()
                    .await
            }
            PaymentKind::DebtPayment => {
                DebtPayment::query()
                    .filter(DebtPayment::id.eq(id))
                    .filter(self.bank_money())
                    .exists()
                    .await
            }
        }
    }
}

/// Pemilik found this QRIS or transfer money in the store's account.
#[model]
pub struct PaymentCheck {
    pub id: u64,
    pub sale_id: Option<u64>,
    pub order_id: Option<u64>,
    pub debt_payment_id: Option<u64>,
    pub checked_by: u64,
    pub unchecked_at: Option<Timestamp>,
    pub unchecked_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PaymentCheck {
    /// Ticks of the payment `id` of `kind`, including taken back ones.
    pub fn of(kind: PaymentKind, id: u64) -> Condition {
        match kind {
            PaymentKind::Sale => PaymentCheck::sale_id.eq(id),
            PaymentKind::Deposit => PaymentCheck::order_id.eq(id),
            PaymentKind::DebtPayment => PaymentCheck::debt_payment_id.eq(id),
        }
    }

    /// The payment this ticks off.
    pub fn payment(&self) -> Option<(PaymentKind, u64)> {
        self.sale_id
            .map(|id| (PaymentKind::Sale, id))
            .or(self.order_id.map(|id| (PaymentKind::Deposit, id)))
            .or(self.debt_payment_id.map(|id| (PaymentKind::DebtPayment, id)))
    }
}

pub struct PaymentCheckPolicy;

#[policy]
impl PaymentCheckPolicy {
    /// Only pemilik see the store's account.
    pub fn manage(user: &User) -> bool {
        user.is_pemilik()
    }
}
