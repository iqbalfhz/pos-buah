use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::models::{DAYS_BACK, Expense, User, store_now};

/// Notes a cost pemilik paid outside the drawer on `paid_on`, today or up to `DAYS_BACK` days before.
pub async fn record(user: &User, paid_on: Date, amount: u32, note: &str) -> laravel::Result<Expense> {
    let today = store_now()?.date();
    if paid_on > today {
        invalid!(paid_on => "Tanggal bayar belum terjadi. Pilih hari ini atau sebelumnya.");
    }
    if paid_on < Expense::earliest_paid_on(today)? {
        invalid!(paid_on => format!("Tanggal bayar paling lama {DAYS_BACK} hari yang lalu."));
    }

    create!(Expense {
        user_id: user.id,
        paid_on,
        amount,
        note,
    })
    .await
}

/// Takes the cost out of the net profit. A cost can only be cancelled once.
pub async fn cancel(user: &User, expense: &Expense, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut expense = Expense::query().lock_for_update().find_or_fail(expense.id).await?;
        if expense.cancelled_at.is_some() {
            invalid!(reason => "Biaya ini sudah dibatalkan.");
        }

        update!(expense {
            cancelled_at: laravel::now(),
            cancelled_by: user.id,
            cancel_reason: reason,
        })
        .await?;

        Ok(())
    })
    .await
}
