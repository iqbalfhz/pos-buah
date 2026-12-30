use std::collections::{BTreeMap, HashMap};
use std::slice;

use laravel::Enum;
use laravel::auth::policy;
use laravel::db::{self, Json};
use laravel::model::{Column, ComparableTo, model};
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp, ToSpan, ZonedDateTime};
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::models::{
    Advance, CashOut, DebtPayment, MovementKind, Order, PaymentMethod, Sale, SaleReturn, StockMovement,
    SupplierPayment, User,
};

/// Rupiah notes and coins a drawer may hold.
const DENOMINATIONS: [u32; 10] = [100_000, 50_000, 20_000, 10_000, 5_000, 2_000, 1_000, 500, 200, 100];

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

/// How many pieces of each note and coin, by its value in rupiah.
pub type CashCount = BTreeMap<u32, u32>;

/// The rupiah in `count`, which may hold only notes and coins rupiah has.
pub fn cash_total(count: &CashCount) -> laravel::Result<u32> {
    if count.keys().any(|value| !DENOMINATIONS.contains(value)) {
        invalid!(cash_count => "Ada pecahan uang yang tidak dikenal. Muat ulang halaman, lalu hitung lagi.");
    }

    Ok(count.iter().map(|(value, pieces)| value * pieces).sum())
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
    /// How many of each note and coin `counted_cash` was. Empty for a drawer counted as one sum.
    pub cash_count: Option<Json<CashCount>>,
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
    /// returned fruit. Minus the cash taken out, paid to suppliers, paid back for cancelled orders and
    /// returns, and lent as kasbon.
    pub async fn expected_cash(&self) -> laravel::Result<i64> {
        Ok(ShiftDrawer::of(self).await?.expected_cash)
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

/// Where a shift's drawer money came from and went, besides its opening cash and cash sales, and
/// what that leaves.
#[derive(Serialize)]
pub struct ShiftDrawer {
    pub debt_payments: i64,
    pub deposits: i64,
    pub refunded_by_suppliers: i64,
    pub cash_taken_out: i64,
    pub paid_to_suppliers: i64,
    pub refunded_deposits: i64,
    pub refunded_returns: i64,
    /// Kasbon karyawan borrowed from the drawer.
    pub advances: i64,
    pub expected_cash: i64,
    pub cash_difference: Option<i64>,
}

impl ShiftDrawer {
    pub async fn of(shift: &Shift) -> laravel::Result<ShiftDrawer> {
        Ok(DrawerTotals::of(slice::from_ref(shift)).await?.drawer(shift))
    }

    /// By shift id, in the same few queries however many shifts there are.
    pub async fn of_each(shifts: &[Shift]) -> laravel::Result<HashMap<u64, ShiftDrawer>> {
        let totals = DrawerTotals::of(shifts).await?;

        Ok(shifts.iter().map(|shift| (shift.id, totals.drawer(shift))).collect())
    }
}

/// The sums behind drawers, by shift id. A shift with nothing for one is left out of it.
struct DrawerTotals {
    /// Cash sales that weren't voided.
    cash_sold: HashMap<u64, i64>,
    /// What deposits paid before on those sales, since the deposit's shift took that cash.
    paid_before: HashMap<u64, i64>,
    /// The cash part of sales paid partly by QRIS or transfer, leaving out voided ones.
    cash_parts: HashMap<u64, i64>,
    /// Bon paid off in cash, leaving out cancelled payments.
    debt_payments: HashMap<u64, i64>,
    /// Only cash deposits name the shift that took them.
    deposits: HashMap<u64, i64>,
    /// Minus, like the stock that went back, leaving out cancelled returns.
    returned_to_suppliers: HashMap<u64, i64>,
    cash_taken_out: HashMap<u64, i64>,
    paid_to_suppliers: HashMap<u64, i64>,
    /// Deposits of cancelled orders paid back from the drawer.
    refunded_deposits: HashMap<u64, i64>,
    /// Cash paid back for fruit customers returned.
    refunded_returns: HashMap<u64, i64>,
    /// Kasbon from the drawer, leaving out cancelled ones.
    advances: HashMap<u64, i64>,
}

impl DrawerTotals {
    async fn of(shifts: &[Shift]) -> laravel::Result<DrawerTotals> {
        let ids: Vec<u64> = shifts.iter().map(|shift| shift.id).collect();
        let cash_sales = || {
            db::table("sales")
                .filter(Sale::payment_method.eq(PaymentMethod::Cash))
                .filter(Sale::voided_at.is_null())
        };
        let cash_debt_payments = db::table("debt_payments")
            .filter(DebtPayment::payment_method.eq(PaymentMethod::Cash))
            .filter(DebtPayment::cancelled_at.is_null());
        let supplier_returns = db::table("stock_movements")
            .filter(StockMovement::kind.eq(MovementKind::ReturPemasok))
            .filter(StockMovement::cancelled_at.is_null());
        let supplier_payments = db::table("supplier_payments").filter(SupplierPayment::cancelled_at.is_null());
        let cash_outs = db::table("cash_outs").filter(CashOut::cancelled_at.is_null());
        let advances = db::table("advances").filter(Advance::cancelled_at.is_null());

        Ok(DrawerTotals {
            cash_sold: sum_by_shift(cash_sales(), Sale::shift_id, Sale::total, &ids).await?,
            paid_before: sum_by_shift(cash_sales(), Sale::shift_id, Sale::deposit, &ids).await?,
            cash_parts: sum_by_shift(
                db::table("sales").filter(Sale::voided_at.is_null()),
                Sale::shift_id,
                Sale::cash_part,
                &ids,
            )
            .await?,
            debt_payments: sum_by_shift(cash_debt_payments, DebtPayment::shift_id, DebtPayment::amount, &ids).await?,
            deposits: sum_by_shift(db::table("orders"), Order::shift_id, Order::deposit, &ids).await?,
            returned_to_suppliers: sum_by_shift(supplier_returns, StockMovement::shift_id, StockMovement::cost, &ids)
                .await?,
            cash_taken_out: sum_by_shift(cash_outs, CashOut::shift_id, CashOut::amount, &ids).await?,
            paid_to_suppliers: sum_by_shift(
                supplier_payments,
                SupplierPayment::shift_id,
                SupplierPayment::amount,
                &ids,
            )
            .await?,
            refunded_deposits: sum_by_shift(db::table("orders"), Order::refund_shift_id, Order::deposit, &ids).await?,
            refunded_returns: sum_by_shift(
                db::table("sale_returns"),
                SaleReturn::shift_id,
                SaleReturn::refund,
                &ids,
            )
            .await?,
            advances: sum_by_shift(advances, Advance::shift_id, Advance::amount, &ids).await?,
        })
    }

    fn drawer(&self, shift: &Shift) -> ShiftDrawer {
        let of_shift = |totals: &HashMap<u64, i64>| totals.get(&shift.id).copied().unwrap_or(0);
        let debt_payments = of_shift(&self.debt_payments);
        let deposits = of_shift(&self.deposits);
        let refunded_by_suppliers = -of_shift(&self.returned_to_suppliers);
        let cash_taken_out = of_shift(&self.cash_taken_out);
        let paid_to_suppliers = of_shift(&self.paid_to_suppliers);
        let refunded_deposits = of_shift(&self.refunded_deposits);
        let refunded_returns = of_shift(&self.refunded_returns);
        let advances = of_shift(&self.advances);

        let cash_sold = of_shift(&self.cash_sold) - of_shift(&self.paid_before) + of_shift(&self.cash_parts);
        let cash_in = cash_sold + debt_payments + deposits + refunded_by_suppliers;
        let cash_out = cash_taken_out + paid_to_suppliers + refunded_deposits + refunded_returns + advances;
        let expected_cash = i64::from(shift.opening_cash) + cash_in - cash_out;

        ShiftDrawer {
            debt_payments,
            deposits,
            refunded_by_suppliers,
            cash_taken_out,
            paid_to_suppliers,
            refunded_deposits,
            refunded_returns,
            advances,
            cash_difference: shift.cash_difference(expected_cash),
            expected_cash,
        }
    }
}

#[derive(db::FromRow)]
struct ShiftTotal {
    shift_id: u64,
    total: i64,
}

/// Sums `amount` over the `rows` of these shifts, by the shift in `shift`.
async fn sum_by_shift<M, T, A>(
    rows: db::Builder,
    shift: Column<M, T>,
    amount: Column<M, A>,
    shift_ids: &[u64],
) -> laravel::Result<HashMap<u64, i64>>
where
    u64: ComparableTo<T>,
{
    let totals: Vec<ShiftTotal> = rows
        .filter(shift.is_in(shift_ids.iter().copied()))
        .select([shift.expr().alias("shift_id"), amount.sum().alias("total")])
        .group_by([shift])
        .get()
        .await?;

    Ok(totals.into_iter().map(|row| (row.shift_id, row.total)).collect())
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
        Self::sees(user, shift)
    }

    pub fn close(user: &User, shift: &Shift) -> bool {
        user.id == shift.user_id && shift.closed_at.is_none()
    }

    /// Pemilik may change their mind until a payment covers the shift.
    pub fn review(user: &User, shift: &Shift) -> bool {
        user.is_pemilik() && shift.payroll_id.is_none()
    }

    /// Its receipt sums up a drawer that's done, counted or not.
    pub fn print(user: &User, shift: &Shift) -> bool {
        Self::sees(user, shift) && shift.closed_at.is_some()
    }
}

impl ShiftPolicy {
    fn sees(user: &User, shift: &Shift) -> bool {
        user.id == shift.user_id || user.is_pemilik()
    }
}
