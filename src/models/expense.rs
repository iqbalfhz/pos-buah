use laravel::auth::policy;
use laravel::model::model;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};

use crate::models::User;

/// How many days back a cost may be paid, so one noted late still lands on its day while older
/// reports stay as they were.
pub const DAYS_BACK: i32 = 31;

/// Rent, electricity, or fuel pemilik paid outside the drawer. It lowers the net profit on the day
/// it was paid. Never deleted, only cancelled once.
#[model]
pub struct Expense {
    pub id: u64,
    /// Who noted it.
    pub user_id: u64,
    /// The store day it was paid.
    pub paid_on: Date,
    pub amount: u32,
    /// What the money was for.
    pub note: String,
    pub cancelled_at: Option<Timestamp>,
    pub cancelled_by: Option<u64>,
    pub cancel_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Expense {
    /// The earliest day a cost noted `today` may have been paid.
    pub fn earliest_paid_on(today: Date) -> laravel::Result<Date> {
        Ok(today.checked_sub(DAYS_BACK.days())?)
    }
}

pub struct ExpensePolicy;

#[policy]
impl ExpensePolicy {
    /// Money paid outside the drawer is pemilik's business.
    pub fn manage(user: &User) -> bool {
        user.is_pemilik()
    }
}
