use std::collections::{BTreeMap, HashMap};

use laravel::db::{self, Condition};
use laravel::model::Column;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{
    DebtPayment, MovementKind, PaymentMethod, Product, Role, STORE_TIMEZONE, Sale, SaleItem, SellBy, Shift,
    StockMovement, User,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    #[default]
    Hari,
    Minggu,
    Bulan,
}

/// Store days (WIB) from `first` to `last`, both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct StoreDays {
    pub first: Date,
    pub last: Date,
}

impl StoreDays {
    pub fn single(date: Date) -> StoreDays {
        StoreDays {
            first: date,
            last: date,
        }
    }

    /// The day, week, or month that holds `date`. Weeks run from Monday to Sunday.
    pub fn around(date: Date, period: Period) -> laravel::Result<StoreDays> {
        match period {
            Period::Hari => Ok(StoreDays::single(date)),
            Period::Minggu => {
                let monday = date.checked_sub(date.weekday().to_monday_zero_offset().days())?;

                Ok(StoreDays {
                    first: monday,
                    last: monday.checked_add(6.days())?,
                })
            }
            Period::Bulan => Ok(StoreDays {
                first: date.first_of_month(),
                last: date.last_of_month(),
            }),
        }
    }

    pub fn include<M>(&self, time: Column<M, Timestamp>) -> laravel::Result<Condition> {
        let start = self.first.in_tz(STORE_TIMEZONE)?.timestamp();
        let end = self.last.tomorrow()?.in_tz(STORE_TIMEZONE)?.timestamp();

        Ok(time.ge(start) & time.lt(end))
    }
}

/// A sale that wasn't voided.
#[derive(db::FromRow)]
pub struct ValidSale {
    created_at: Timestamp,
    payment_method: PaymentMethod,
    tax: u32,
    total: u32,
    /// Value of the stock it took, which is minus like the movements it sums.
    stock_value: i64,
}

impl ValidSale {
    pub async fn during(days: StoreDays, cashier: Option<&User>) -> laravel::Result<Vec<ValidSale>> {
        db::table("sales")
            .join("stock_movements", StockMovement::sale_id.eq(Sale::id))
            .filter(StockMovement::kind.eq(MovementKind::Terjual))
            .filter(Sale::voided_at.is_null())
            .filter(days.include(Sale::created_at)?)
            .when_some(cashier, |query, cashier| query.filter(Sale::user_id.eq(cashier.id)))
            .select(["sales.created_at", "sales.payment_method", "sales.tax", "sales.total"])
            .add_select([StockMovement::cost.sum().alias("stock_value")])
            .group_by([Sale::id])
            .get()
            .await
    }
}

/// Money in by method, from sales and from bon paid off. Bon is sold but not paid yet, so it isn't money in.
#[derive(Default, Serialize)]
pub struct PaymentTotals {
    cash: i64,
    qris: i64,
    transfer: i64,
    bon: i64,
    /// Bon paid off, already counted in its method.
    bon_paid: i64,
}

impl PaymentTotals {
    /// `sales` are the valid sales of the same days and cashier, which the caller already has.
    pub async fn during(
        days: StoreDays,
        cashier: Option<&User>,
        sales: &[ValidSale],
    ) -> laravel::Result<PaymentTotals> {
        let debt_payments = DebtPayment::query()
            .filter(DebtPayment::cancelled_at.is_null())
            .filter(days.include(DebtPayment::created_at)?)
            .when_some(cashier, |query, cashier| {
                query.filter(DebtPayment::user_id.eq(cashier.id))
            })
            .get()
            .await?;
        let mut totals = PaymentTotals::default();

        for sale in sales {
            *totals.of_method(sale.payment_method) += i64::from(sale.total);
        }
        for payment in &debt_payments {
            *totals.of_method(payment.payment_method) += i64::from(payment.amount);
            totals.bon_paid += i64::from(payment.amount);
        }

        Ok(totals)
    }

    fn of_method(&mut self, method: PaymentMethod) -> &mut i64 {
        match method {
            PaymentMethod::Cash => &mut self.cash,
            PaymentMethod::Qris => &mut self.qris,
            PaymentMethod::Transfer => &mut self.transfer,
            PaymentMethod::Bon => &mut self.bon,
        }
    }
}

/// Profit is what sales leave after tax and the cost of the fruit sold and of the fruit thrown away,
/// corrected by what stock counts found missing or extra.
#[derive(Default, Serialize)]
pub struct Earnings {
    transactions: u32,
    sales: i64,
    tax: i64,
    cost: i64,
    discarded: i64,
    /// Minus when counts found less fruit than recorded, plus when they found more.
    stock_difference: i64,
    profit: i64,
}

impl Earnings {
    pub fn total(days: &BTreeMap<Date, Earnings>) -> Earnings {
        let mut total = Earnings::default();

        for day in days.values() {
            total.transactions += day.transactions;
            total.sales += day.sales;
            total.tax += day.tax;
            total.cost += day.cost;
            total.discarded += day.discarded;
            total.stock_difference += day.stock_difference;
            total.profit += day.profit;
        }

        total
    }

    fn add_sale(&mut self, sale: &ValidSale) {
        self.transactions += 1;
        self.sales += i64::from(sale.total);
        self.tax += i64::from(sale.tax);
        self.cost -= sale.stock_value;
        self.profit += i64::from(sale.total) - i64::from(sale.tax) + sale.stock_value;
    }

    fn add_movement(&mut self, movement: &StockMovement) {
        match movement.kind {
            MovementKind::Opname => self.stock_difference += movement.cost,
            _ => self.discarded -= movement.cost,
        }
        self.profit += movement.cost;
    }
}

/// Earnings of each store day that sold fruit, threw it away, or counted stock.
pub async fn earnings_by_day(days: StoreDays, sales: &[ValidSale]) -> laravel::Result<BTreeMap<Date, Earnings>> {
    let movements = StockMovement::query()
        .filter(StockMovement::kind.is_in([MovementKind::Terbuang, MovementKind::Opname]))
        .filter(days.include(StockMovement::created_at)?)
        .get()
        .await?;
    let mut earnings: BTreeMap<Date, Earnings> = BTreeMap::new();

    for sale in sales {
        earnings.entry(store_date(sale.created_at)?).or_default().add_sale(sale);
    }
    for movement in &movements {
        earnings
            .entry(store_date(movement.created_at)?)
            .or_default()
            .add_movement(movement);
    }

    Ok(earnings)
}

/// One store day's earnings, also for a day that sold nothing.
#[derive(Serialize)]
pub struct DayEarnings {
    date: Date,
    #[serde(flatten)]
    earnings: Earnings,
}

impl DayEarnings {
    pub async fn every_day(days: StoreDays) -> laravel::Result<Vec<DayEarnings>> {
        let sales = ValidSale::during(days, None).await?;
        let mut earnings = earnings_by_day(days, &sales).await?;
        let mut every_day = Vec::new();
        let mut date = days.first;

        while date <= days.last {
            every_day.push(DayEarnings {
                date,
                earnings: earnings.remove(&date).unwrap_or_default(),
            });
            date = date.tomorrow()?;
        }

        Ok(every_day)
    }
}

/// A product by how much it sold, counting the money after discounts.
#[derive(Serialize)]
pub struct BestSeller {
    product_id: u64,
    product_name: String,
    sell_by: SellBy,
    quantity: u64,
    sales: u64,
}

impl BestSeller {
    pub async fn during(days: StoreDays, limit: usize) -> laravel::Result<Vec<BestSeller>> {
        let valid_sales = Sale::query()
            .filter(Sale::voided_at.is_null())
            .filter(days.include(Sale::created_at)?)
            .select_column(Sale::id);
        let items = SaleItem::query()
            .filter(SaleItem::sale_id.is_in(valid_sales))
            .get()
            .await?;
        let mut by_product: HashMap<u64, BestSeller> = HashMap::new();

        for item in items {
            let seller = by_product.entry(item.product_id).or_insert_with(|| BestSeller {
                product_id: item.product_id,
                product_name: item.product_name.clone(),
                sell_by: item.sell_by,
                quantity: 0,
                sales: 0,
            });
            seller.quantity += u64::from(item.quantity);
            seller.sales += u64::from(item.subtotal);
        }

        let mut best: Vec<BestSeller> = by_product.into_values().collect();
        best.sort_by(|first, second| {
            second
                .sales
                .cmp(&first.sales)
                .then_with(|| first.product_name.cmp(&second.product_name))
        });
        best.truncate(limit);

        Ok(best)
    }
}

pub async fn negative_stock() -> laravel::Result<Vec<Product>> {
    Product::query()
        .filter(Product::stock.lt(0))
        .order_by(Product::name)
        .get()
        .await
}

/// Offline sales whose numbers didn't match the server's, until pemilik check them, whatever their date.
pub async fn sales_to_review() -> laravel::Result<Vec<Sale>> {
    Sale::query()
        .filter(Sale::needs_review.eq(true))
        .filter(Sale::voided_at.is_null())
        .order_by(Sale::id)
        .get()
        .await
}

/// Discounts on sales that weren't voided, which those sales already left out of their totals.
pub async fn discounts(days: StoreDays) -> laravel::Result<i64> {
    let total: Option<i64> = db::table("sale_items")
        .join("sales", SaleItem::sale_id.eq(Sale::id))
        .filter(Sale::voided_at.is_null())
        .filter(days.include(Sale::created_at)?)
        .sum(SaleItem::discount)
        .await?;

    Ok(total.unwrap_or(0))
}

fn store_date(time: Timestamp) -> laravel::Result<Date> {
    Ok(time.in_tz(STORE_TIMEZONE)?.date())
}

/// A stock change someone typed in: stock in, fruit thrown away, packing, or a stock count.
#[derive(db::FromRow, Serialize)]
pub struct StockNote {
    id: u64,
    #[db(rename = "type")]
    kind: MovementKind,
    quantity: i64,
    cost: i64,
    supplier_name: Option<String>,
    note: Option<String>,
    created_at: Timestamp,
    product_name: String,
    sell_by: SellBy,
    user_name: String,
}

impl StockNote {
    pub async fn during(days: StoreDays) -> laravel::Result<Vec<StockNote>> {
        db::table("stock_movements")
            .join("products", Product::id.eq(StockMovement::product_id))
            .join("users", User::id.eq(StockMovement::user_id))
            .filter(StockMovement::kind.is_in([
                MovementKind::Masuk,
                MovementKind::Terbuang,
                MovementKind::Packing,
                MovementKind::Opname,
            ]))
            .filter(days.include(StockMovement::created_at)?)
            .select([
                "stock_movements.*",
                "products.name as product_name",
                "products.sell_by",
                "users.name as user_name",
            ])
            .order_by(StockMovement::id)
            .get()
            .await
    }
}

#[derive(Serialize)]
pub struct ShiftSummary {
    #[serde(flatten)]
    shift: Shift,
    cashier: String,
    is_uncounted: bool,
    cash_difference: Option<i64>,
    overtime_minutes: Option<i64>,
    overtime_waits: bool,
}

impl ShiftSummary {
    /// Shifts opened on these days.
    pub async fn during(days: StoreDays, cashier: Option<&User>) -> laravel::Result<Vec<ShiftSummary>> {
        let shifts = Shift::query()
            .filter(days.include(Shift::opened_at)?)
            .when_some(cashier, |query, cashier| query.filter(Shift::user_id.eq(cashier.id)))
            .order_by(Shift::opened_at)
            .get()
            .await?;

        ShiftSummary::of(shifts).await
    }

    /// Shifts opened on these days that ended without anyone counting the drawer.
    pub async fn uncounted_during(days: StoreDays) -> laravel::Result<Vec<ShiftSummary>> {
        let mut uncounted = Vec::new();

        for shift in Shift::query()
            .filter(days.include(Shift::opened_at)?)
            .order_by(Shift::opened_at)
            .get()
            .await?
        {
            if shift.is_uncounted()? {
                uncounted.push(shift);
            }
        }

        ShiftSummary::of(uncounted).await
    }

    /// Karyawan's shifts that wait for pemilik before they're paid, whatever their date: offline ones
    /// nobody checked, and overtime nobody approved or rejected.
    pub async fn to_review() -> laravel::Result<Vec<ShiftSummary>> {
        let karyawan = User::query().filter(User::role.eq(Role::Karyawan)).get().await?;
        let unpaid = Shift::query()
            .filter(Shift::user_id.is_in(karyawan.iter().map(|user| user.id)))
            .filter(Shift::payroll_id.is_null())
            .filter(Shift::pay_refused.eq(false))
            .order_by(Shift::opened_at)
            .get()
            .await?;
        let cashiers: HashMap<u64, &User> = karyawan.iter().map(|user| (user.id, user)).collect();
        let mut waiting = Vec::new();

        for shift in unpaid {
            if shift.needs_review || shift.overtime_waits(cashiers[&shift.user_id])? {
                waiting.push(shift);
            }
        }

        ShiftSummary::of(waiting).await
    }

    pub async fn of(shifts: Vec<Shift>) -> laravel::Result<Vec<ShiftSummary>> {
        let users = User::query().get().await?;
        let cashiers: HashMap<u64, &User> = users.iter().map(|user| (user.id, user)).collect();
        let mut summaries = Vec::with_capacity(shifts.len());

        for shift in shifts {
            let cashier = cashiers[&shift.user_id];
            summaries.push(ShiftSummary {
                cashier: cashier.name.clone(),
                is_uncounted: shift.is_uncounted()?,
                cash_difference: shift.cash_difference(shift.expected_cash().await?),
                overtime_minutes: shift.overtime_minutes()?,
                overtime_waits: shift.overtime_waits(cashier)?,
                shift,
            });
        }

        Ok(summaries)
    }
}
