use laravel::Enum;
use laravel::auth::policy;
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp, ToSpan, ZonedDateTime};
use serde::{Deserialize, Serialize};

use crate::models::{
    CashOut, DebtPayment, MovementKind, Order, PaymentMethod, Sale, SaleReturn, StockMovement, SupplierPayment, User,
};

/// The store's clock (WIB). Shift rules follow it, while the database stores UTC.
pub const STORE_TIMEZONE: &str = "Asia/Jakarta";
const SHIFT_CHANGE_HOUR: i8 = 15;
const CLOSING_HOUR: i8 = 22;
/// How far the cashier PC's clock may be off before an offline sale's time looks wrong.
const CLOCK_DRIFT_MINUTES: i64 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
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

#[model]
pub struct Shift {
    pub id: u64,
    /// Names the shift on the cashier PC, which also opens shifts the server hasn't seen yet.
    pub uuid: Uuid,
    pub user_id: u64,
    #[column("type")]
    pub kind: ShiftKind,
    pub opening_cash: u32,
    pub opened_at: Timestamp,
    /// Closed without `counted_cash` means "belum dihitung".
    pub closed_at: Option<Timestamp>,
    pub counted_cash: Option<u32>,
    /// Opened or closed while the connection was down, so its times come from the cashier PC's clock.
    #[default]
    pub is_offline: bool,
    /// The payment that covered this shift.
    pub payroll_id: Option<u64>,
    /// A karyawan's shift with times from the cashier PC, which pemilik check before it's paid.
    #[default]
    pub needs_review: bool,
    /// Pemilik judged the shift made up, so no payment covers it.
    #[default]
    pub pay_refused: bool,
    /// Pemilik's answer to the overtime, `None` until they give one. Only approved overtime is paid.
    pub overtime_approved: Option<bool>,
}

impl Shift {
    pub async fn open_for(user: &User) -> laravel::Result<Option<Shift>> {
        Shift::query()
            .filter(Shift::user_id.eq(user.id))
            .filter(Shift::closed_at.is_null())
            .first()
            .await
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

    /// The shift whose drawer is in use now, whoever runs it. The store has one drawer, so one shift is open.
    pub async fn running() -> laravel::Result<Option<Shift>> {
        let open = Shift::query().filter(Shift::closed_at.is_null()).first().await?;

        match open {
            Some(shift) if !shift.has_ended()? => Ok(Some(shift)),
            _ => Ok(None),
        }
    }

    /// Opening cash plus the shift's cash sales that weren't voided, less the deposits orders paid
    /// before, cash bon payments that weren't cancelled, cash deposits, and cash suppliers paid back for
    /// returned fruit. Minus the cash taken out, paid to suppliers, and paid back for cancelled orders
    /// and returns.
    pub async fn expected_cash(&self) -> laravel::Result<i64> {
        let cash_sales = || {
            Sale::query()
                .filter(Sale::shift_id.eq(self.id))
                .filter(Sale::payment_method.eq(PaymentMethod::Cash))
                .filter(Sale::voided_at.is_null())
        };
        let sold: Option<i64> = cash_sales().sum(Sale::total).await?;
        let paid_before: Option<i64> = cash_sales().sum(Sale::deposit).await?;
        let cash_payments: Option<i64> = DebtPayment::query()
            .filter(DebtPayment::shift_id.eq(self.id))
            .filter(DebtPayment::payment_method.eq(PaymentMethod::Cash))
            .filter(DebtPayment::cancelled_at.is_null())
            .sum(DebtPayment::amount)
            .await?;
        // Only cash deposits name the shift that took them.
        let deposits: Option<i64> = Order::query()
            .filter(Order::shift_id.eq(self.id))
            .sum(Order::deposit)
            .await?;

        let cash_in = sold.unwrap_or(0) - paid_before.unwrap_or(0)
            + cash_payments.unwrap_or(0)
            + deposits.unwrap_or(0)
            + self.refunded_by_suppliers().await?;

        let cash_out = self.cash_taken_out().await?
            + self.paid_to_suppliers().await?
            + self.refunded_deposits().await?
            + self.refunded_returns().await?;

        Ok(i64::from(self.opening_cash) + cash_in - cash_out)
    }

    /// Cash suppliers paid back into the drawer for fruit returned to them, leaving out cancelled
    /// returns.
    pub async fn refunded_by_suppliers(&self) -> laravel::Result<i64> {
        let returned: Option<i64> = StockMovement::query()
            .filter(StockMovement::shift_id.eq(self.id))
            .filter(StockMovement::kind.eq(MovementKind::ReturPemasok))
            .filter(StockMovement::cancelled_at.is_null())
            .sum(StockMovement::cost)
            .await?;

        Ok(-returned.unwrap_or(0))
    }

    /// Cash paid back from the drawer for fruit customers returned.
    pub async fn refunded_returns(&self) -> laravel::Result<i64> {
        let refunded: Option<i64> = SaleReturn::query()
            .filter(SaleReturn::shift_id.eq(self.id))
            .sum(SaleReturn::refund)
            .await?;

        Ok(refunded.unwrap_or(0))
    }

    /// Deposits of cancelled orders paid back from the drawer.
    pub async fn refunded_deposits(&self) -> laravel::Result<i64> {
        let refunded: Option<i64> = Order::query()
            .filter(Order::refund_shift_id.eq(self.id))
            .sum(Order::deposit)
            .await?;

        Ok(refunded.unwrap_or(0))
    }

    /// Cash paid to suppliers out of the drawer, leaving out cancelled payments.
    pub async fn paid_to_suppliers(&self) -> laravel::Result<i64> {
        let paid: Option<i64> = SupplierPayment::query()
            .filter(SupplierPayment::shift_id.eq(self.id))
            .filter(SupplierPayment::cancelled_at.is_null())
            .sum(SupplierPayment::amount)
            .await?;

        Ok(paid.unwrap_or(0))
    }

    /// Cash out of the drawer that wasn't cancelled.
    pub async fn cash_taken_out(&self) -> laravel::Result<i64> {
        let taken: Option<i64> = CashOut::query()
            .filter(CashOut::shift_id.eq(self.id))
            .filter(CashOut::cancelled_at.is_null())
            .sum(CashOut::amount)
            .await?;

        Ok(taken.unwrap_or(0))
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

    /// A karyawan's overtime nobody approved or rejected yet, which holds the shift back from payment.
    /// Pemilik aren't paid wages, and a payment or a refused shift settles it.
    pub fn overtime_waits(&self, cashier: &User) -> laravel::Result<bool> {
        if cashier.is_pemilik() || self.payroll_id.is_some() || self.pay_refused || self.overtime_approved.is_some() {
            return Ok(false);
        }

        Ok(self.overtime_minutes()?.is_some_and(|minutes| minutes > 0))
    }

    /// The overtime wages pay for.
    pub fn approved_overtime_minutes(&self) -> laravel::Result<i64> {
        if self.overtime_approved != Some(true) {
            return Ok(0);
        }

        Ok(self.overtime_minutes()?.unwrap_or(0))
    }

    /// The store day (WIB) it belongs to, even when it closes after midnight.
    pub fn opened_on(&self) -> laravel::Result<Date> {
        Ok(self.opened_at.in_tz(STORE_TIMEZONE)?.date())
    }

    fn opening_day_at(&self, hour: i8) -> laravel::Result<Timestamp> {
        Ok(self.opened_on()?.at(hour, 0, 0, 0).in_tz(STORE_TIMEZONE)?.timestamp())
    }
}

pub fn store_now() -> laravel::Result<ZonedDateTime> {
    Ok(laravel::now().in_tz(STORE_TIMEZONE)?)
}

/// Whole store days from `time` to `today`, so a debt from last night is a day old this morning.
pub fn store_days_since(time: Timestamp, today: Date) -> laravel::Result<i64> {
    Ok(i64::from(time.in_tz(STORE_TIMEZONE)?.date().until(today)?.get_days()))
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

    /// Pemilik may change their mind until a payment covers the shift.
    pub fn review(user: &User, shift: &Shift) -> bool {
        user.is_pemilik() && shift.payroll_id.is_none()
    }
}
