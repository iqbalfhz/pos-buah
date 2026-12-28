use laravel::Enum;
use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Shift, User, store_days_since, store_now};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MovementKind {
    Masuk,
    Terbuang,
    Packing,
    Terjual,
    Batal,
    /// A stock count set the stock to what was weighed. Its value counts toward profit, minus or plus.
    Opname,
    /// Takes a cancelled stock entry back out. Its note says why.
    BatalMasuk,
    /// Puts back fruit a cancelled discard took away. Its note says why.
    BatalTerbuang,
    /// Undoes one row of a cancelled packing: its fruit comes back in, its pakets go out. Its note
    /// says why.
    BatalPacking,
    /// Fruit a customer brought back, at the value it left with. Its note says why.
    Retur,
}

/// Whether the supplier was paid when the stock came in, or the store pays later (tempo).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StockPayment {
    Lunas,
    Tempo,
}

/// One change to a product's stock. `quantity` and `cost` share a sign: plus adds stock and its
/// value, minus takes them away.
#[model]
pub struct StockMovement {
    pub id: u64,
    pub product_id: u64,
    pub user_id: u64,
    #[column("type")]
    pub kind: MovementKind,
    pub quantity: i64,
    pub cost: i64,
    /// Only for `masuk`.
    pub supplier_id: Option<u64>,
    /// The supplier's name the day the stock came in, as the stock card shows it.
    pub supplier_name: Option<String>,
    /// Only for `masuk`: the store owes the supplier `cost` until payments cover it.
    #[default]
    pub on_credit: bool,
    pub note: Option<String>,
    pub sale_id: Option<u64>,
    /// Only for `masuk` and the paket's `packing` row: the product's average cost just before. Empty
    /// for rows older than cancelling them.
    pub previous_avg_cost: Option<u32>,
    /// Only for the fruit a packing took: the paket's `packing` row. Empty for packings older than
    /// cancelling them.
    pub packing_id: Option<u64>,
    /// Only for `masuk`, `terbuang`, and every `packing` row, once a `batal_masuk`, `batal_terbuang`,
    /// or `batal_packing` undid it.
    pub cancelled_at: Option<Timestamp>,
    pub cancelled_by: Option<u64>,
    pub cancel_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl StockMovement {
    /// Stock that came in, or a `404` for any other change to the stock.
    pub async fn stock_entry(id: u64) -> laravel::Result<StockMovement> {
        StockMovement::of_kind(MovementKind::Masuk, id).await
    }

    /// Fruit thrown away, or a `404` for any other change to the stock.
    pub async fn stock_loss(id: u64) -> laravel::Result<StockMovement> {
        StockMovement::of_kind(MovementKind::Terbuang, id).await
    }

    /// The paket's row of a packing, the one pakets came in on, or a `404` for any other change to
    /// the stock, the fruit the packing took included.
    pub async fn packing(id: u64) -> laravel::Result<StockMovement> {
        StockMovement::query()
            .filter(StockMovement::kind.eq(MovementKind::Packing))
            .filter(StockMovement::quantity.gt(0))
            .find_or_fail(id)
            .await
    }

    async fn of_kind(kind: MovementKind, id: u64) -> laravel::Result<StockMovement> {
        StockMovement::query()
            .filter(StockMovement::kind.eq(kind))
            .find_or_fail(id)
            .await
    }
}

pub struct StockEntryPolicy;

#[policy]
impl StockEntryPolicy {
    /// Karyawan see the stock they recorded.
    pub fn view(user: &User, entry: &StockMovement) -> bool {
        user.is_pemilik() || entry.user_id == user.id
    }

    /// Pemilik fix any stock entry, whenever.
    pub async fn cancel(user: &User, entry: &StockMovement) -> laravel::Result<bool> {
        if user.is_pemilik() {
            return Ok(true);
        }

        recorded_during_open_shift(user, entry).await
    }
}

pub struct StockLossPolicy;

#[policy]
impl StockLossPolicy {
    /// Karyawan see the fruit they threw away.
    pub fn view(user: &User, loss: &StockMovement) -> bool {
        user.is_pemilik() || loss.user_id == user.id
    }

    /// Only today's, so a past day's report never changes.
    pub async fn cancel(user: &User, loss: &StockMovement) -> laravel::Result<bool> {
        if !recorded_today(loss)? {
            return Ok(false);
        }
        if user.is_pemilik() {
            return Ok(true);
        }

        recorded_during_open_shift(user, loss).await
    }
}

pub struct PackingPolicy;

#[policy]
impl PackingPolicy {
    /// Only pemilik pack, and only today's packing, so a past day's stock notes never change.
    pub async fn cancel(user: &User, packing: &StockMovement) -> laravel::Result<bool> {
        Ok(user.is_pemilik() && recorded_today(packing)?)
    }
}

/// On the store's day (WIB) that is today.
fn recorded_today(movement: &StockMovement) -> laravel::Result<bool> {
    Ok(store_days_since(movement.created_at, store_now()?.date())? == 0)
}

/// Karyawan fix only what they recorded during the shift they have open.
async fn recorded_during_open_shift(user: &User, movement: &StockMovement) -> laravel::Result<bool> {
    if movement.user_id != user.id {
        return Ok(false);
    }

    let open_shift = Shift::open_for(user).await?;

    Ok(open_shift.is_some_and(|shift| movement.created_at >= shift.opened_at))
}
