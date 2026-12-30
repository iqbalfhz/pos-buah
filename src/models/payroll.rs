use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{User, store_days_since, store_now};

/// Wages paid to a karyawan. The numbers stay as they were paid, whatever changes later. Cancelling
/// one puts its shifts back unpaid.
#[model]
pub struct Payroll {
    pub id: u64,
    pub user_id: u64,
    pub first_day: Date,
    pub last_day: Date,
    pub shift_count: u32,
    pub shift_wage: u32,
    pub overtime_minutes: u32,
    /// For each hour.
    pub overtime_wage: u32,
    pub bonus: u32,
    pub deduction: u32,
    /// Taken off the karyawan's kasbon, on top of `deduction`.
    pub advance_deduction: u32,
    pub note: Option<String>,
    pub total: u32,
    /// Who paid. Empty for wages paid before it was noted.
    pub paid_by: Option<u64>,
    pub created_at: Timestamp,
    pub cancelled_at: Option<Timestamp>,
    pub cancelled_by: Option<u64>,
    pub cancel_reason: Option<String>,
}

impl Payroll {
    /// What the karyawan earned: the money paid, plus the kasbon it took off, which they had in hand
    /// already.
    pub fn wages(&self) -> i64 {
        i64::from(self.total) + i64::from(self.advance_deduction)
    }

    /// A payment for the same karyawan made after this one and still standing.
    async fn has_later_payment(&self) -> laravel::Result<bool> {
        Payroll::query()
            .filter(Payroll::user_id.eq(self.user_id))
            .filter(Payroll::id.gt(self.id))
            .filter(Payroll::cancelled_at.is_null())
            .exists()
            .await
    }
}

pub struct PayrollPolicy;

#[policy]
impl PayrollPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_pemilik()
    }

    /// Pemilik keep the profit, so only karyawan are paid wages.
    pub fn create(user: &User, account: &User) -> bool {
        user.is_pemilik() && !account.is_pemilik()
    }

    /// Only today's, so a past day's report never changes, and only the karyawan's latest, so a shift
    /// opened again on a paid day still counts once when it's paid again.
    pub async fn cancel(user: &User, payroll: &Payroll) -> laravel::Result<bool> {
        if !user.is_pemilik() || store_days_since(payroll.created_at, store_now()?.date())? != 0 {
            return Ok(false);
        }

        Ok(!payroll.has_later_payment().await?)
    }
}
