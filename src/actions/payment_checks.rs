use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{PaymentCheck, PaymentKind, Settings, User};

/// Notes that pemilik found the QRIS or transfer money of payment `id` in the store's account.
pub async fn check(user: &User, kind: PaymentKind, id: u64) -> laravel::Result<PaymentCheck> {
    db::transaction(async |_| {
        Settings::hold().await?;
        if !kind.brought_bank_money(id).await? {
            invalid!(id => "Ini bukan uang QRIS atau transfer yang masuk.");
        }
        let checked = PaymentCheck::query()
            .filter(PaymentCheck::of(kind, id))
            .filter(PaymentCheck::unchecked_at.is_null())
            .exists()
            .await?;
        if checked {
            invalid!(id => "Pembayaran ini sudah dicentang.");
        }

        let (sale_id, order_id, debt_payment_id) = match kind {
            PaymentKind::Sale => (Some(id), None, None),
            PaymentKind::Deposit => (None, Some(id), None),
            PaymentKind::DebtPayment => (None, None, Some(id)),
        };
        create!(PaymentCheck {
            sale_id,
            order_id,
            debt_payment_id,
            checked_by: user.id,
        })
        .await
    })
    .await
}

/// Takes back a tick made by mistake. It stays on record, for Aktivitas.
pub async fn uncheck(user: &User, check: &PaymentCheck) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let mut check = PaymentCheck::query().lock_for_update().find_or_fail(check.id).await?;
        if check.unchecked_at.is_some() {
            invalid!(payment_check => "Centang ini sudah dibatalkan.");
        }

        update!(check {
            unchecked_at: laravel::now(),
            unchecked_by: user.id,
        })
        .await?;

        Ok(())
    })
    .await
}
