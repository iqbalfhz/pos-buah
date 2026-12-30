//! QRIS and transfer money that should reach the store's account, for pemilik to tick off once they find
//! it there.

use std::collections::{BTreeMap, HashMap};

use laravel::db::{self, Condition};
use laravel::model::Column;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;

use super::{StoreDays, store_date};
use crate::models::{
    Customer, DebtPayment, Order, PaymentCheck, PaymentKind, PaymentMethod, STORE_TIMEZONE, Sale, Settings, User,
};

/// QRIS and transfers nobody found in the account after this many store days need a look.
const DAYS_TO_REACH_ACCOUNT: i64 = 2;

#[derive(Serialize)]
pub struct BankPayment {
    pub kind: PaymentKind,
    /// Of the sale, order, or bon payment.
    pub id: u64,
    pub paid_at: Timestamp,
    pub method: PaymentMethod,
    pub amount: u32,
    pub description: String,
    pub href: String,
    pub check: Option<CheckMark>,
    /// Taken before pemilik began ticking payments off, so it never waits in Perlu dicek.
    pub is_before_checks: bool,
}

/// Who found the payment in the account, and when.
#[derive(Serialize)]
pub struct CheckMark {
    pub id: u64,
    pub checked_by: String,
    pub checked_at: Timestamp,
}

/// A store day with QRIS or transfers nobody found in the account yet.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct UncheckedDay {
    pub date: Date,
    pub count: u32,
    pub amount: u64,
}

impl BankPayment {
    /// Taken on `days`, the oldest first, with the ticks they have.
    pub async fn during(days: StoreDays) -> laravel::Result<Vec<BankPayment>> {
        let mut payments = bank_money(
            days.include(Sale::created_at)?,
            days.include(Order::created_at)?,
            days.include(DebtPayment::created_at)?,
        )
        .await?;
        let checks_from = Settings::current().await?.payment_checks_from;
        let mut marks = check_marks(&payments).await?;
        for payment in &mut payments {
            payment.is_before_checks = checks_from.is_some_and(|from| payment.paid_at < from);
            payment.check = marks.remove(&(payment.kind, payment.id));
        }

        Ok(payments)
    }

    /// The payments `checks` tick off, as they stand now, voided or cancelled ones too.
    pub async fn checked(checks: &[PaymentCheck]) -> laravel::Result<HashMap<(PaymentKind, u64), BankPayment>> {
        let paid: Vec<(PaymentKind, u64)> = checks.iter().filter_map(PaymentCheck::payment).collect();
        let payments = load(
            Sale::id.is_in(ids_of(PaymentKind::Sale, &paid)),
            Order::id.is_in(ids_of(PaymentKind::Deposit, &paid)),
            DebtPayment::id.is_in(ids_of(PaymentKind::DebtPayment, &paid)),
        )
        .await?;

        Ok(payments
            .into_iter()
            .map(|payment| ((payment.kind, payment.id), payment))
            .collect())
    }
}

impl UncheckedDay {
    /// Days up to `DAYS_TO_REACH_ACCOUNT` before `today` with money nobody found yet, the oldest first.
    /// Money taken before pemilik began ticking payments off stays out.
    pub async fn until(today: Date) -> laravel::Result<Vec<UncheckedDay>> {
        let last = today.checked_sub(DAYS_TO_REACH_ACCOUNT.days())?;
        let end = last.tomorrow()?.in_tz(STORE_TIMEZONE)?.timestamp();
        let from = Settings::current().await?.payment_checks_from;
        let unchecked = bank_money(
            waiting(Sale::created_at, from, end)
                & !db::exists(active_checks().filter(PaymentCheck::sale_id.eq(Sale::id))),
            waiting(Order::created_at, from, end)
                & !db::exists(active_checks().filter(PaymentCheck::order_id.eq(Order::id))),
            waiting(DebtPayment::created_at, from, end)
                & !db::exists(active_checks().filter(PaymentCheck::debt_payment_id.eq(DebtPayment::id))),
        )
        .await?;

        let mut days: BTreeMap<Date, UncheckedDay> = BTreeMap::new();
        for payment in unchecked {
            let date = store_date(payment.paid_at)?;
            let day = days.entry(date).or_insert(UncheckedDay {
                date,
                count: 0,
                amount: 0,
            });
            day.count += 1;
            day.amount += u64::from(payment.amount);
        }

        Ok(days.into_values().collect())
    }
}

/// The QRIS and transfer money still standing among the sales, order deposits, and bon payments that each
/// match their filter, the oldest first.
async fn bank_money(
    sale_filter: Condition,
    deposit_filter: Condition,
    debt_payment_filter: Condition,
) -> laravel::Result<Vec<BankPayment>> {
    load(
        PaymentKind::Sale.bank_money() & sale_filter,
        PaymentKind::Deposit.bank_money() & deposit_filter,
        PaymentKind::DebtPayment.bank_money() & debt_payment_filter,
    )
    .await
}

/// Sales, order deposits, and bon payments that each match their filter, the oldest first.
async fn load(
    sale_filter: Condition,
    deposit_filter: Condition,
    debt_payment_filter: Condition,
) -> laravel::Result<Vec<BankPayment>> {
    let sales = Sale::query().filter(sale_filter).order_by(Sale::id).get().await?;
    let orders = Order::query().filter(deposit_filter).order_by(Order::id).get().await?;
    let debt_payments = DebtPayment::query()
        .filter(debt_payment_filter)
        .order_by(DebtPayment::id)
        .get()
        .await?;
    let customers: HashMap<u64, String> = Customer::query()
        .filter(Customer::id.is_in(debt_payments.iter().map(|payment| payment.customer_id)))
        .get()
        .await?
        .into_iter()
        .map(|customer| (customer.id, customer.name))
        .collect();

    let mut payments: Vec<BankPayment> = sales.into_iter().map(from_sale).collect();
    payments.extend(orders.into_iter().filter_map(from_deposit));
    payments.extend(
        debt_payments
            .into_iter()
            .map(|payment| from_debt_payment(&customers[&payment.customer_id], payment)),
    );
    payments.sort_by_key(|payment| payment.paid_at);

    Ok(payments)
}

fn from_sale(sale: Sale) -> BankPayment {
    BankPayment {
        kind: PaymentKind::Sale,
        id: sale.id,
        paid_at: sale.created_at,
        method: sale.payment_method,
        // A picked-up order's DP came earlier, as its own payment, and a cash part went into the drawer.
        amount: sale.total - sale.deposit - sale.cash_part,
        description: format!("Struk {}", sale.number),
        href: format!("/sales/{}", sale.id),
        check: None,
        is_before_checks: false,
    }
}

fn from_deposit(order: Order) -> Option<BankPayment> {
    Some(BankPayment {
        kind: PaymentKind::Deposit,
        id: order.id,
        paid_at: order.created_at,
        method: order.deposit_method?,
        amount: order.deposit,
        description: format!("DP pesanan {}", order.customer_name),
        href: format!("/orders/{}", order.id),
        check: None,
        is_before_checks: false,
    })
}

fn from_debt_payment(customer: &str, payment: DebtPayment) -> BankPayment {
    BankPayment {
        kind: PaymentKind::DebtPayment,
        id: payment.id,
        paid_at: payment.created_at,
        method: payment.payment_method,
        amount: payment.amount,
        description: format!("Bayar bon {customer}"),
        href: format!("/debt-payments/{}", payment.id),
        check: None,
        is_before_checks: false,
    }
}

/// The ticks that still stand on `payments`, by the payment each ticks off.
async fn check_marks(payments: &[BankPayment]) -> laravel::Result<HashMap<(PaymentKind, u64), CheckMark>> {
    let paid: Vec<(PaymentKind, u64)> = payments.iter().map(|payment| (payment.kind, payment.id)).collect();
    let checks = active_checks()
        .filter(
            PaymentCheck::sale_id.is_in(ids_of(PaymentKind::Sale, &paid))
                | PaymentCheck::order_id.is_in(ids_of(PaymentKind::Deposit, &paid))
                | PaymentCheck::debt_payment_id.is_in(ids_of(PaymentKind::DebtPayment, &paid)),
        )
        .get()
        .await?;
    let names: HashMap<u64, String> = User::query()
        .filter(User::id.is_in(checks.iter().map(|check| check.checked_by)))
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user.name))
        .collect();

    Ok(checks
        .into_iter()
        .filter_map(|check| {
            let mark = CheckMark {
                id: check.id,
                checked_by: names[&check.checked_by].clone(),
                checked_at: check.created_at,
            };

            Some((check.payment()?, mark))
        })
        .collect())
}

fn ids_of(kind: PaymentKind, payments: &[(PaymentKind, u64)]) -> Vec<u64> {
    payments
        .iter()
        .filter(|(of, _)| *of == kind)
        .map(|(_, id)| *id)
        .collect()
}

fn active_checks() -> db::Builder<PaymentCheck> {
    PaymentCheck::query().filter(PaymentCheck::unchecked_at.is_null())
}

/// Taken before `end`, and not before pemilik began ticking payments off.
fn waiting<M>(time: Column<M, Timestamp>, from: Option<Timestamp>, end: Timestamp) -> Condition {
    let before_end = time.lt(end);

    match from {
        Some(from) => before_end & time.ge(from),
        None => before_end,
    }
}
