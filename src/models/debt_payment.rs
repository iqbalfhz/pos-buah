use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::{PaymentMethod, Shift, User};

/// Money a customer paid off their bon.
#[model]
pub struct DebtPayment {
    pub id: u64,
    pub customer_id: u64,
    /// Who took the money.
    pub user_id: u64,
    /// The shift that took the money. Empty when pemilik took QRIS or transfer without a shift.
    pub shift_id: Option<u64>,
    pub amount: u32,
    /// Cash, QRIS, or transfer.
    pub payment_method: PaymentMethod,
    /// What the customer still owed after paying, as the receipt prints it.
    pub customer_debt: u32,
    pub cancelled_at: Option<Timestamp>,
    pub cancelled_by: Option<u64>,
    pub cancel_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct DebtPaymentPolicy;

#[policy]
impl DebtPaymentPolicy {
    /// Karyawan cancel payments only while that shift is still open, so its drawer count stays right.
    pub async fn cancel(user: &User, payment: &DebtPayment) -> laravel::Result<bool> {
        if user.is_pemilik() {
            return Ok(true);
        }

        let open_shift = Shift::open_for(user).await?;

        Ok(open_shift.is_some_and(|shift| payment.shift_id == Some(shift.id)))
    }
}
