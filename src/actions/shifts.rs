use laravel::db;
use laravel::model::{create, update};
use laravel::str::{self, Uuid};
use laravel::time::Timestamp;

use crate::models::{Shift, ShiftKind, User};

/// A shift as the cashier PC knows it, after opening or closing it while the connection was down.
pub struct OfflineShift {
    pub uuid: Uuid,
    pub kind: ShiftKind,
    pub opening_cash: u32,
    pub opened_at: Timestamp,
    /// `None` while the shift is still running.
    pub closing: Option<OfflineClosing>,
}

pub struct OfflineClosing {
    pub closed_at: Timestamp,
    pub counted_cash: u32,
}

pub async fn open(user: &User, kind: ShiftKind, opening_cash: u32) -> laravel::Result<Shift> {
    db::transaction(async |_| {
        // The store has one drawer, so a shift someone left open ends uncounted.
        let left_open = Shift::query().filter(Shift::closed_at.is_null());
        update!(left_open {
            closed_at: laravel::now()
        })
        .await?;

        create!(Shift {
            uuid: str::uuid(),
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

/// Brings the server up to date with the cashier PC. Sending the same shift again changes nothing.
pub async fn record_offline(cashier: &User, offline: &OfflineShift) -> laravel::Result<()> {
    db::transaction(async |_| {
        let saved = Shift::query()
            .filter(Shift::uuid.eq(offline.uuid))
            .lock_for_update()
            .first()
            .await?;
        let mut shift = match saved {
            Some(shift) => shift,
            None => open_offline(cashier, offline).await?,
        };

        // The server may have ended the shift as "belum dihitung" before the count arrived.
        if let Some(closing) = &offline.closing
            && shift.counted_cash.is_none()
        {
            update!(shift {
                closed_at: closing.closed_at,
                counted_cash: closing.counted_cash,
                is_offline: true,
            })
            .await?;
        }

        Ok(())
    })
    .await
}

/// Takes the shift's place among the others by its opening time, since it may arrive hours later.
async fn open_offline(cashier: &User, offline: &OfflineShift) -> laravel::Result<Shift> {
    let left_open = Shift::query()
        .filter(Shift::closed_at.is_null())
        .filter(Shift::opened_at.le(offline.opened_at));
    update!(left_open {
        closed_at: offline.opened_at
    })
    .await?;

    let next = Shift::query()
        .filter(Shift::opened_at.gt(offline.opened_at))
        .order_by(Shift::opened_at)
        .first()
        .await?;

    create!(Shift {
        uuid: offline.uuid,
        user_id: cashier.id,
        kind: offline.kind,
        opening_cash: offline.opening_cash,
        opened_at: offline.opened_at,
        closed_at: next.map(|shift| shift.opened_at),
        is_offline: true,
    })
    .await
}
