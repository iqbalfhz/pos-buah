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
    pub supplier_name: Option<String>,
    pub note: Option<String>,
    pub sale_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
