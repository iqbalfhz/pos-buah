use laravel::db;
use laravel::model::{create, update};

use crate::models::{Shift, ShiftKind, User};

pub async fn open(user: &User, kind: ShiftKind, opening_cash: u32) -> laravel::Result<Shift> {
    db::transaction(async |_| {
        // The store has one drawer, so a shift someone left open ends uncounted.
        let left_open = Shift::query().filter(Shift::closed_at.is_null());
        update!(left_open {
            closed_at: laravel::now()
        })
        .await?;

        create!(Shift {
            user_id: user.id,
            kind,
            opening_cash,
            opened_at: laravel::now(),
        })
        .await
    })
    .await
}

/// Closing without `counted_cash` marks the shift "belum dihitung".
pub async fn close(shift: &mut Shift, counted_cash: Option<u32>) -> laravel::Result<()> {
    update!(shift {
        closed_at: laravel::now(),
        counted_cash,
    })
    .await?;

    Ok(())
}
