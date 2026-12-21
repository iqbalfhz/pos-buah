use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::User;

/// Wages paid to a karyawan. The numbers stay as they were paid, whatever changes later.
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
    pub note: Option<String>,
    pub total: u32,
    pub created_at: Timestamp,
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
}
