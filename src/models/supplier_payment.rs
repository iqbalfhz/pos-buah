use laravel::model::model;
use laravel::time::Timestamp;

/// Money pemilik paid a supplier off stock bought on credit.
#[model]
pub struct SupplierPayment {
    pub id: u64,
    pub supplier_id: u64,
    pub user_id: u64,
    /// The shift whose drawer the cash came from. Empty when paid outside the drawer.
    pub shift_id: Option<u64>,
    pub amount: u32,
    pub cancelled_at: Option<Timestamp>,
    pub cancelled_by: Option<u64>,
    pub cancel_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
