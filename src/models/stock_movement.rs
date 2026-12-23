use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
