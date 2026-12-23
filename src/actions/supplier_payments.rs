use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{Settings, Shift, Supplier, SupplierPayment, User};

/// Pays `supplier` off stock bought on credit. Paid from the drawer, the cash comes out of
/// `shift`'s. Sales and other payments wait for it, so neither the debt nor the drawer can change
/// in between.
pub async fn record(
    user: &User,
    shift: Option<&Shift>,
    supplier: &Supplier,
    amount: u32,
) -> laravel::Result<SupplierPayment> {
    db::transaction(async |_| {
        Settings::hold().await?;
        if i64::from(amount) > supplier.debt().await? {
            invalid!(amount => "Lebih dari sisa utang ke pemasok ini.");
        }
        if let Some(shift) = shift
            && i64::from(amount) > shift.expected_cash().await?
        {
            invalid!(amount => "Lebih dari uang yang seharusnya ada di laci.");
        }

        create!(SupplierPayment {
            supplier_id: supplier.id,
            user_id: user.id,
            shift_id: shift.map(|shift| shift.id),
            amount,
        })
        .await
    })
    .await
}

/// Puts the amount back on what the store owes, and cash paid from the drawer back in it. A
/// payment can only be cancelled once.
pub async fn cancel(user: &User, payment: &SupplierPayment, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let mut payment = SupplierPayment::query()
            .lock_for_update()
            .find_or_fail(payment.id)
            .await?;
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
