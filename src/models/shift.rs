use laravel::Enum;
use laravel::auth::policy;
use laravel::crypt;
use laravel::model::model;
use laravel::time::{Dates, Timestamp, ToSpan, ZonedDateTime};
use serde::{Deserialize, Serialize};

use crate::models::{PaymentMethod, Sale, User};

/// The store's clock (WIB). Shift rules follow it, while the database stores UTC.
pub const STORE_TIMEZONE: &str = "Asia/Jakarta";
const SHIFT_CHANGE_HOUR: i8 = 15;
const CLOSING_HOUR: i8 = 22;
/// How far the cashier PC's clock may be off before an offline sale's time looks wrong.
const CLOCK_DRIFT_MINUTES: i64 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ShiftKind {
    Reguler,
    #[serde(rename = "shift_1")]
    Shift1,
    #[serde(rename = "shift_2")]
    Shift2,
}

impl ShiftKind {
    /// Shift 1 before 15.00, Shift 2 from then on. Only pemilik may also pick Reguler.
    pub fn choices_for(user: &User, now: &ZonedDateTime) -> Vec<ShiftKind> {
        let by_clock = if now.hour() < SHIFT_CHANGE_HOUR {
            ShiftKind::Shift1
        } else {
            ShiftKind::Shift2
        };

        if user.is_pemilik() {
            vec![ShiftKind::Reguler, by_clock]
        } else {
            vec![by_clock]
        }
    }
}

/// Encrypted into a shift's pass.
#[derive(Serialize, Deserialize)]
struct ShiftPass {
    shift_id: u64,
}

#[model]
pub struct Shift {
    pub id: u64,
    pub user_id: u64,
    #[column("type")]
    pub kind: ShiftKind,
    pub opening_cash: u32,
    pub opened_at: Timestamp,
    /// Closed without `counted_cash` means "belum dihitung".
    pub closed_at: Option<Timestamp>,
    pub counted_cash: Option<u32>,
}

impl Shift {
    pub async fn open_for(user: &User) -> laravel::Result<Option<Shift>> {
        Shift::query()
            .filter(Shift::user_id.eq(user.id))
            .filter(Shift::closed_at.is_null())
            .first()
            .await
    }

    /// Lets the browser prove which shift made an offline sale, because someone else may be logged
    /// in by the time the sale is sent.
    pub fn pass(&self) -> laravel::Result<String> {
        crypt::encrypt(ShiftPass { shift_id: self.id })
    }

    /// `None` when the server never issued the pass.
    pub async fn from_pass(pass: &str) -> laravel::Result<Option<Shift>> {
        let Ok(pass) = crypt::decrypt::<ShiftPass>(pass) else {
            return Ok(None);
        };

        Shift::find(pass.shift_id).await
    }

    /// Shift 1 ends at 15.00 on the day it opened. Other shifts end when the cashier closes them.
    pub fn ends_at(&self) -> laravel::Result<Option<Timestamp>> {
        if self.kind != ShiftKind::Shift1 {
            return Ok(None);
        }

        Ok(Some(self.opening_day_at(SHIFT_CHANGE_HOUR)?))
    }

    pub fn has_ended(&self) -> laravel::Result<bool> {
        let now = laravel::now().timestamp();

        Ok(self.ends_at()?.is_some_and(|ends_at| now >= ends_at))
    }

    /// Whether a sale at `time` fits this shift, give or take the PC clock's drift.
    pub fn covers(&self, time: Timestamp) -> laravel::Result<bool> {
        let drift = CLOCK_DRIFT_MINUTES.minutes();
        let now = laravel::now().timestamp();
        let end = [self.ends_at()?, self.closed_at]
            .into_iter()
            .flatten()
            .fold(now, Timestamp::min);

        Ok(time >= self.opened_at.checked_sub(drift)? && time <= end.checked_add(drift)?)
    }

    /// Opening cash plus the shift's cash sales that weren't voided.
    pub async fn expected_cash(&self) -> laravel::Result<i64> {
        let cash_sales: Option<i64> = Sale::query()
            .filter(Sale::shift_id.eq(self.id))
            .filter(Sale::payment_method.eq(PaymentMethod::Cash))
            .filter(Sale::voided_at.is_null())
            .sum(Sale::total)
            .await?;

        Ok(i64::from(self.opening_cash) + cash_sales.unwrap_or(0))
    }

    /// Minus means cash is missing from the drawer. `None` while uncounted.
    pub fn cash_difference(&self, expected_cash: i64) -> Option<i64> {
        self.counted_cash.map(|counted| i64::from(counted) - expected_cash)
    }

    /// Ended with nobody counting the drawer, including a Shift 1 left open past 15.00.
    pub fn is_uncounted(&self) -> laravel::Result<bool> {
        Ok(self.counted_cash.is_none() && (self.closed_at.is_some() || self.has_ended()?))
    }

    /// Whole minutes worked past 22.00. `None` for running and uncounted shifts, because an
    /// uncounted shift closes whenever the next one opens.
    pub fn overtime_minutes(&self) -> laravel::Result<Option<i64>> {
        let (Some(closed_at), Some(_)) = (self.closed_at, self.counted_cash) else {
            return Ok(None);
        };
        let overtime_start = self.opening_day_at(CLOSING_HOUR)?.max(self.opened_at);

        Ok(Some(overtime_start.diff_in_minutes(&closed_at).max(0)))
    }

    fn opening_day_at(&self, hour: i8) -> laravel::Result<Timestamp> {
        let opened_on = self.opened_at.in_tz(STORE_TIMEZONE)?.date();

        Ok(opened_on.at(hour, 0, 0, 0).in_tz(STORE_TIMEZONE)?.timestamp())
    }
}

pub fn store_now() -> laravel::Result<ZonedDateTime> {
    Ok(laravel::now().in_tz(STORE_TIMEZONE)?)
}

pub struct ShiftPolicy;

#[policy]
impl ShiftPolicy {
    pub fn view(user: &User, shift: &Shift) -> bool {
        user.id == shift.user_id || user.is_pemilik()
    }

    pub fn close(user: &User, shift: &Shift) -> bool {
        user.id == shift.user_id && shift.closed_at.is_none()
    }
}
