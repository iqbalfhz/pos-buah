use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::actions::shifts;
use crate::models::{Advance, Settings, User};

/// Lends `karyawan` money ahead of their wages, from the running shift's drawer, up to what it should
/// hold, or from outside the drawer. Sales and payments wait for it, so the drawer can't change in
/// between.
pub async fn record(
    user: &User,
    karyawan: &User,
    amount: u32,
    note: Option<&str>,
    from_drawer: bool,
) -> laravel::Result<Advance> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let shift_id = shifts::paying_drawer(Some(from_drawer), amount).await?;

        create!(Advance {
            user_id: karyawan.id,
            recorded_by: user.id,
            shift_id,
            amount,
            note,
        })
        .await
    })
    .await
}

/// Counts the money as never lent, back in its drawer if it left one. Kasbon that wages paid back
/// already stays, and each one is cancelled only once.
pub async fn cancel(user: &User, advance: &Advance, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
        // Holding the account keeps a payment from taking this kasbon off in between, as paying does.
        User::query().lock_for_update().find_or_fail(advance.user_id).await?;
        let mut advance = Advance::query().lock_for_update().find_or_fail(advance.id).await?;
        if advance.cancelled_at.is_some() {
            invalid!(reason => "Kasbon ini sudah dibatalkan.");
        }
        if !is_unpaid(&advance).await? {
            invalid!(reason => "Kasbon ini sudah ikut dipotong dari gaji, jadi tidak bisa dibatalkan.");
        }

        update!(advance {
            cancelled_at: laravel::now(),
            cancelled_by: user.id,
            cancel_reason: reason,
        })
        .await?;

        Ok(())
    })
    .await
}

/// Whether what the karyawan still owes covers all of it, so wages took nothing of it yet.
pub async fn is_unpaid(advance: &Advance) -> laravel::Result<bool> {
    Ok(Advance::owed_by(advance.user_id).await? >= i64::from(advance.amount))
}
