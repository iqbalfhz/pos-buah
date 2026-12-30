use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::{Payroll, Shift, User};

/// Money a karyawan borrowed ahead of their wages (kasbon), from the drawer or from outside it. Wages
/// pay it back. Never deleted, only cancelled once.
#[model]
pub struct Advance {
    pub id: u64,
    /// The karyawan who borrowed it.
    pub user_id: u64,
    /// The pemilik who gave it.
    pub recorded_by: u64,
    /// The drawer it left. `None` when it was paid from outside the drawer.
    pub shift_id: Option<u64>,
    pub amount: u32,
    pub note: Option<String>,
    pub cancelled_at: Option<Timestamp>,
    pub cancelled_by: Option<u64>,
    pub cancel_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Advance {
    /// What the karyawan still owes: kasbon that wasn't cancelled, less what wages that weren't
    /// cancelled took off it.
    pub async fn owed_by(karyawan_id: u64) -> laravel::Result<i64> {
        let borrowed: Option<i64> = Advance::query()
            .filter(Advance::user_id.eq(karyawan_id))
            .filter(Advance::cancelled_at.is_null())
            .sum(Advance::amount)
            .await?;
        let paid_back: Option<i64> = Payroll::query()
            .filter(Payroll::user_id.eq(karyawan_id))
            .filter(Payroll::cancelled_at.is_null())
            .sum(Payroll::advance_deduction)
            .await?;

        Ok(borrowed.unwrap_or(0) - paid_back.unwrap_or(0))
    }
}

pub struct AdvancePolicy;

#[policy]
impl AdvancePolicy {
    /// Pemilik aren't paid wages, so only karyawan borrow against them.
    pub fn manage(user: &User, account: &User) -> bool {
        user.is_pemilik() && !account.is_pemilik()
    }

    /// Kasbon from a drawer only while its shift runs, so a drawer that was counted stays as it was.
    pub async fn cancel(user: &User, advance: &Advance) -> laravel::Result<bool> {
        if !user.is_pemilik() {
            return Ok(false);
        }
        let Some(shift_id) = advance.shift_id else {
            return Ok(true);
        };

        Ok(Shift::running().await?.is_some_and(|shift| shift.id == shift_id))
    }
}
