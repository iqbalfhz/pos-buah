use laravel::db;
use laravel::model::{create, update};
use laravel::str::{self, Uuid};
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::models::{CashCount, Settings, Shift, ShiftKind, User, cash_total};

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
    /// Empty from a cashier PC that counted the drawer as one sum, before it counted note by note.
    pub cash_count: Option<CashCount>,
}

pub async fn open(user: &User, kind: ShiftKind, opening_cash: u32) -> laravel::Result<Shift> {
    db::transaction(async |_| {
        Settings::hold().await?;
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

/// Closes the shift with its drawer counted note by note and coin by coin.
pub async fn close_counted(shift: &mut Shift, cash_count: &CashCount) -> laravel::Result<()> {
    let counted_cash = cash_total(cash_count)?;
    update!(shift {
        closed_at: laravel::now(),
        counted_cash,
        cash_count,
    })
    .await?;

    Ok(())
}

/// Brings the server up to date with the cashier PC. Sending the same shift again changes nothing.
pub async fn record_offline(cashier: &User, offline: &OfflineShift) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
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
                closed_at: closing_time(&shift, closing.closed_at),
                counted_cash: closing.counted_cash,
                cash_count: closing.cash_count.as_ref(),
                is_offline: true,
                needs_review: needs_review(cashier, shift.payroll_id),
            })
            .await?;
        }

        Ok(())
    })
    .await
}

/// Times from the cashier PC decide a karyawan's wages, so pemilik check them first. Pemilik aren't paid
/// wages, and a shift that was already paid stays as it was.
fn needs_review(cashier: &User, payroll_id: Option<u64>) -> bool {
    !cashier.is_pemilik() && payroll_id.is_none()
}

/// The PC's closing time, kept between the opening and the moment the server ended the shift, so a count
/// that arrives late can't add overtime after someone else took over the drawer.
fn closing_time(shift: &Shift, closed_at: Timestamp) -> Timestamp {
    let closed_at = shift.closed_at.map_or(closed_at, |ended| ended.min(closed_at));

    closed_at.max(shift.opened_at)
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
        needs_review: needs_review(cashier, None),
    })
    .await
}

/// The running shift whose drawer pays `amount` out for pemilik, or `None` when they pay it from outside
/// the drawer.
pub(super) async fn paying_drawer(from_drawer: Option<bool>, amount: u32) -> laravel::Result<Option<u64>> {
    match from_drawer {
        None => invalid!(from_drawer => "Pilih dari laci atau di luar laci."),
        Some(false) => Ok(None),
        Some(true) => {
            let Some(shift) = Shift::running().await? else {
                invalid!(from_drawer => "Belum ada shift yang buka, jadi laci belum dipakai. Pilih di luar laci.");
            };
            if i64::from(amount) > shift.expected_cash().await? {
                invalid!(from_drawer => "Lebih dari uang yang seharusnya ada di laci.");
            }

            Ok(Some(shift.id))
        }
    }
}
