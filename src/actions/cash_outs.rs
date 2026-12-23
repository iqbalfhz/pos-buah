use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{CashOut, CashOutKind, Settings, Shift, User};

/// Takes money out of `shift`'s drawer, up to what the drawer should hold. Sales and payments wait
/// for it, so the drawer can't change in between.
pub async fn record(
    user: &User,
    shift: &Shift,
    kind: CashOutKind,
    amount: u32,
    note: &str,
) -> laravel::Result<CashOut> {
    db::transaction(async |_| {
        Settings::hold().await?;
        if i64::from(amount) > shift.expected_cash().await? {
            invalid!(amount => "Lebih dari uang yang seharusnya ada di laci.");
        }

        create!(CashOut {
            user_id: user.id,
            shift_id: shift.id,
            kind,
            amount,
            note,
        })
        .await
    })
    .await
}

/// Counts the money as back in the drawer. A cash out can only be cancelled once.
pub async fn cancel(user: &User, cash_out: &CashOut, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let mut cash_out = CashOut::query().lock_for_update().find_or_fail(cash_out.id).await?;
        if cash_out.cancelled_at.is_some() {
            invalid!(reason => "Kas keluar ini sudah dibatalkan.");
        }

        update!(cash_out {
            cancelled_at: laravel::now(),
            cancelled_by: user.id,
            cancel_reason: reason,
        })
        .await?;

        Ok(())
    })
    .await
}
