use laravel::Enum;
use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Shift, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CashOutKind {
    /// Plastic bags, ice, parking: money the store spends, so it lowers profit.
    BiayaToko,
    /// Money pemilik take for themselves. It leaves the drawer without being spent, so profit stays.
    DiambilPemilik,
}

/// Money taken out of the drawer during a shift.
#[model]
pub struct CashOut {
    pub id: u64,
    /// Who took the money.
    pub user_id: u64,
    /// The shift whose drawer it left.
    pub shift_id: u64,
    #[column("type")]
    pub kind: CashOutKind,
    pub amount: u32,
    /// What the money was for.
    pub note: String,
    pub cancelled_at: Option<Timestamp>,
    pub cancelled_by: Option<u64>,
    pub cancel_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct CashOutPolicy;

#[policy]
impl CashOutPolicy {
    /// Karyawan see what left their own drawer, whoever took it.
    pub async fn view(user: &User, cash_out: &CashOut) -> laravel::Result<bool> {
        if user.is_pemilik() {
            return Ok(true);
        }

        let shift = Shift::find_or_fail(cash_out.shift_id).await?;

        Ok(shift.user_id == user.id)
    }

    /// Karyawan cancel only what they took, while that shift is still open, so its drawer count stays right.
    pub async fn cancel(user: &User, cash_out: &CashOut) -> laravel::Result<bool> {
        if user.is_pemilik() {
            return Ok(true);
        }
        if cash_out.user_id != user.id {
            return Ok(false);
        }

        let open_shift = Shift::open_for(user).await?;

        Ok(open_shift.is_some_and(|shift| shift.id == cash_out.shift_id))
    }
}
