pub mod activities;
pub mod cash_outs;
pub mod customer_display;
pub mod customers;
pub mod dashboard;
pub mod debt_payments;
pub mod expenses;
pub mod markdowns;
pub mod offline_logins;
pub mod offline_sales;
pub mod offline_shifts;
pub mod orders;
pub mod packings;
pub mod payment_checks;
pub mod payrolls;
pub mod price_labels;
pub mod prices;
pub mod products;
pub mod profile;
pub mod report_days;
pub mod report_sales;
pub mod report_workbook;
pub mod reports;
pub mod sales;
pub mod sessions;
pub mod settings;
pub mod shifts;
pub mod shopping_list;
pub mod stock_counts;
pub mod stock_entries;
pub mod stock_losses;
pub mod supplier_payments;
pub mod suppliers;
pub mod users;

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Shift, User};

const TOO_MANY_ATTEMPTS: &str = "Terlalu banyak percobaan. Coba lagi satu menit lagi.";
const PASSWORD_ATTEMPTS_PER_MINUTE: u32 = 5;

/// Stops whoever finds a device logged in from taking the account over with a new password or PIN.
/// The Karyawan page and the profile count guesses together.
async fn confirm_current_password(auth: &Auth<User>, user: &User, current: Option<&Password>) -> laravel::Result<()> {
    let limit = Limit::per_minute(PASSWORD_ATTEMPTS_PER_MINUTE);
    if rate_limit::attempt(&format!("password:{}", user.id), limit)
        .await?
        .is_err()
    {
        invalid!(current_password => TOO_MANY_ATTEMPTS);
    }

    let is_confirmed = match current {
        Some(current) => auth.check_password(current).await?,
        None => false,
    };
    if !is_confirmed {
        invalid!(current_password => "Password sekarang salah.");
    }

    Ok(())
}

/// Who cancelled a bon payment, a cash out, a supplier payment, a stock entry, a discard, a packing,
/// a payroll, or an order, and why.
#[derive(Serialize)]
struct Cancelling {
    by: String,
    reason: Option<String>,
}

impl Cancelling {
    /// `None` until someone cancels it.
    async fn of(cancelled_by: Option<u64>, reason: Option<&str>) -> laravel::Result<Option<Cancelling>> {
        let Some(cancelled_by) = cancelled_by else {
            return Ok(None);
        };

        Ok(Some(Cancelling {
            by: User::find_or_fail(cancelled_by).await?.name,
            reason: reason.map(String::from),
        }))
    }
}

/// The drawer pemilik may pay a supplier or an order's deposit back from: the running shift's,
/// whoever runs it.
#[derive(Serialize)]
struct Drawer {
    cashier: String,
    expected_cash: i64,
}

impl Drawer {
    async fn running() -> laravel::Result<Option<Drawer>> {
        let Some(shift) = Shift::running().await? else {
            return Ok(None);
        };

        Ok(Some(Drawer {
            cashier: User::find_or_fail(shift.user_id).await?.name,
            expected_cash: shift.expected_cash().await?,
        }))
    }
}
