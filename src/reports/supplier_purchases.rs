//! What the store bought from each supplier during a report's days, what it gave back to them, and
//! what it still owes for those purchases.

use std::collections::HashMap;

use serde::Serialize;

use super::StoreDays;
use crate::models::{MovementKind, StockMovement, Supplier};

#[derive(Default, Serialize)]
pub struct SupplierPurchases {
    /// `None` for stock entries typed before suppliers were kept.
    pub(super) supplier_id: Option<u64>,
    pub(super) supplier_name: Option<String>,
    pub(super) entries: u32,
    pub(super) bought: i64,
    /// Given back on these days, whenever it was bought.
    pub(super) returned: i64,
    pub(super) net: i64,
    /// What of these days' entries on credit the store still owes today.
    pub(super) unpaid: i64,
}

impl SupplierPurchases {
    /// The biggest purchases first, then by name, and entries without a supplier last. Cancelled entries
    /// and returns stay out.
    pub async fn during(days: StoreDays) -> laravel::Result<Vec<SupplierPurchases>> {
        let unpaid = Supplier::unpaid_by_entry().await?;
        let mut purchases: HashMap<Option<u64>, SupplierPurchases> = HashMap::new();

        for entry in movements(days, MovementKind::Masuk).await? {
            let left = unpaid.get(&entry.id).copied().unwrap_or(0);
            purchases.entry(entry.supplier_id).or_default().add_entry(&entry, left);
        }
        for supplier_return in movements(days, MovementKind::ReturPemasok).await? {
            purchases
                .entry(supplier_return.supplier_id)
                .or_default()
                .add_return(&supplier_return);
        }

        named(purchases).await
    }

    fn add_entry(&mut self, entry: &StockMovement, unpaid: i64) {
        self.entries += 1;
        self.bought += entry.cost;
        self.net += entry.cost;
        self.unpaid += unpaid;
    }

    /// A return's cost is minus, like the stock it takes away.
    fn add_return(&mut self, supplier_return: &StockMovement) {
        self.returned -= supplier_return.cost;
        self.net += supplier_return.cost;
    }
}

/// Stock entries or returns to suppliers of these days that weren't cancelled.
async fn movements(days: StoreDays, kind: MovementKind) -> laravel::Result<Vec<StockMovement>> {
    StockMovement::query()
        .filter(StockMovement::kind.eq(kind))
        .filter(StockMovement::cancelled_at.is_null())
        .filter(days.include(StockMovement::created_at)?)
        .get()
        .await
}

/// Each supplier under their name now, in the order `during` promises.
async fn named(purchases: HashMap<Option<u64>, SupplierPurchases>) -> laravel::Result<Vec<SupplierPurchases>> {
    let ids: Vec<u64> = purchases.keys().flatten().copied().collect();
    let names: HashMap<u64, String> = Supplier::query()
        .filter(Supplier::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|supplier| (supplier.id, supplier.name))
        .collect();

    let mut rows: Vec<SupplierPurchases> = purchases
        .into_iter()
        .map(|(supplier_id, row)| SupplierPurchases {
            supplier_id,
            supplier_name: supplier_id.map(|id| names[&id].clone()),
            ..row
        })
        .collect();
    rows.sort_by(|first, second| {
        first
            .supplier_id
            .is_none()
            .cmp(&second.supplier_id.is_none())
            .then_with(|| second.bought.cmp(&first.bought))
            .then_with(|| first.supplier_name.cmp(&second.supplier_name))
    });

    Ok(rows)
}
