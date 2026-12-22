use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{Customer, DebtPayment, PaymentMethod, Settings, Shift, User};

/// Records money a customer paid off their bon. Cash goes into `shift`'s drawer, so it needs one.
/// Sales and voids wait for it, so the debt can't change in between.
pub async fn record(
    user: &User,
    shift: Option<&Shift>,
    customer: &Customer,
    amount: u32,
    payment_method: PaymentMethod,
) -> laravel::Result<DebtPayment> {
    if payment_method == PaymentMethod::Cash && shift.is_none() {
        invalid!(payment_method => "Buka shift dulu untuk menerima tunai, karena uangnya masuk laci.");
    }

    db::transaction(async |_| {
        Settings::hold().await?;
        // Below zero means paying more than the customer owes.
        let Ok(customer_debt) = u32::try_from(customer.debt().await? - i64::from(amount)) else {
            invalid!(amount => "Jumlahnya lebih dari sisa utang.");
        };

        create!(DebtPayment {
            customer_id: customer.id,
            user_id: user.id,
            shift_id: shift.map(|shift| shift.id),
            amount,
            payment_method,
            customer_debt,
        })
        .await
    })
    .await
}

/// Puts the amount back on the customer's debt, and cash back out of the drawer. A payment can
/// only be cancelled once.
pub async fn cancel(user: &User, payment: &DebtPayment, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let mut payment = DebtPayment::query().lock_for_update().find_or_fail(payment.id).await?;
        if payment.cancelled_at.is_some() {
            invalid!(reason => "Pembayaran ini sudah dibatalkan.");
        }

        update!(payment {
            cancelled_at: laravel::now(),
            cancelled_by: user.id,
            cancel_reason: reason,
        })
        .await?;

        Ok(())
    })
    .await
}
