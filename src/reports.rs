mod bank_payments;
mod cashiers;
mod exports;
mod shift_sales;
mod supplier_purchases;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;

use laravel::auth::policy;
use laravel::db::{self, Condition};
use laravel::model::{Column, ComparableTo};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan, Unit};
use serde::{Deserialize, Serialize};

use crate::models::{
    CashOut, CashOutKind, DebtPayment, DepositOutcome, Expense, GRAMS_PER_KG, MovementKind, Order, PaymentMethod,
    Payroll, Product, Role, STORE_TIMEZONE, Sale, SaleItem, SaleReturn, SaleReturnItem, SellBy, Settings, Shift,
    ShiftDrawer, StockMovement, Supplier, User, store_days_since,
};

pub use bank_payments::{BankPayment, UncheckedDay};
pub use cashiers::CashierSales;
pub use exports::{Sheet, file_name, workbook};
pub use shift_sales::ShiftSales;
pub use supplier_purchases::SupplierPurchases;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    #[default]
    Hari,
    Minggu,
    Bulan,
    Tahun,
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

    /// The day, week, month, or year that holds `date`. Weeks run from Monday to Sunday.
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
            Period::Tahun => Ok(StoreDays {
                first: date.first_of_year(),
                last: date.last_of_year(),
            }),
        }
    }

    /// The day, week, month, or year before. While these days still run, it stops on the same date, so
    /// half a month isn't held against a whole one.
    pub fn previous(&self, period: Period, today: Date) -> laravel::Result<StoreDays> {
        let first = match period {
            Period::Hari => self.first.yesterday()?,
            Period::Minggu => self.first.checked_sub(1.week())?,
            Period::Bulan => self.first.checked_sub(1.month())?,
            Period::Tahun => self.first.checked_sub(1.year())?,
        };
        let whole = StoreDays::around(first, period)?;
        if !(self.first..=self.last).contains(&today) {
            return Ok(whole);
        }

        // In months and days, so a leap day doesn't move a year's same date.
        let same_day = first.checked_add(self.first.until((Unit::Month, today))?)?;

        Ok(StoreDays {
            first,
            last: same_day.min(whole.last),
        })
    }

    /// Also for a time that may be empty, like when something was cancelled.
    pub fn include<M, T>(&self, time: Column<M, T>) -> laravel::Result<Condition>
    where
        Timestamp: ComparableTo<T>,
    {
        let times = self.times()?;

        Ok(time.ge(times.start) & time.lt(times.end))
    }

    /// From the first day's start up to, without, the start of the day after the last.
    pub fn times(&self) -> laravel::Result<Range<Timestamp>> {
        Ok(self.start()?..self.last.tomorrow()?.in_tz(STORE_TIMEZONE)?.timestamp())
    }

    /// For a column holding a store day rather than a time.
    pub fn include_day<M, T>(&self, day: Column<M, T>) -> Condition
    where
        Date: ComparableTo<T>,
    {
        day.ge(self.first) & day.le(self.last)
    }

    fn start(&self) -> laravel::Result<Timestamp> {
        Ok(self.first.in_tz(STORE_TIMEZONE)?.timestamp())
    }
}

/// The day, week, month, or year a page shows. Without a date, pages show the one holding today.
#[laravel::query]
pub struct PeriodFilters {
    #[default]
    pub period: Period,
    pub date: Option<Date>,
}

impl PeriodFilters {
    /// The days these filters pick, around `today` when they name no date.
    pub fn days(&self, today: Date) -> laravel::Result<StoreDays> {
        StoreDays::around(self.date.unwrap_or(today), self.period)
    }
}

pub struct ReportPolicy;

#[policy]
impl ReportPolicy {
    /// Report files hold cost and profit, which only pemilik may see.
    pub fn download(user: &User) -> bool {
        user.is_pemilik()
    }
}

/// A sale that wasn't voided.
#[derive(db::FromRow)]
pub struct ValidSale {
    created_at: Timestamp,
    /// Who made it.
    user_id: u64,
    payment_method: PaymentMethod,
    /// Paid in cash, the rest going by `payment_method`.
    cash_part: u32,
    tax: u32,
    total: u32,
    /// Part of the total an order paid before.
    deposit: u32,
    /// Part of the total a delivered order charged to bring it.
    shipping_fee: u32,
    /// Value of the stock it took, which is minus like the movements it sums.
    stock_value: i64,
}

impl ValidSale {
    /// What it sold, the ongkir left out.
    fn sold(&self) -> i64 {
        i64::from(self.total) - i64::from(self.shipping_fee)
    }

    pub async fn during(days: StoreDays, cashier: Option<&User>) -> laravel::Result<Vec<ValidSale>> {
        db::table("sales")
            .join("stock_movements", StockMovement::sale_id.eq(Sale::id))
            .filter(StockMovement::kind.eq(MovementKind::Terjual))
            .filter(Sale::voided_at.is_null())
            .filter(days.include(Sale::created_at)?)
            .when_some(cashier, |query, cashier| query.filter(Sale::user_id.eq(cashier.id)))
            .select([
                "sales.created_at",
                "sales.user_id",
                "sales.payment_method",
                "sales.cash_part",
                "sales.tax",
                "sales.total",
                "sales.deposit",
                "sales.shipping_fee",
            ])
            .add_select([StockMovement::cost.sum().alias("stock_value")])
            .group_by([Sale::id])
            .get()
            .await
    }
}

/// What a return paid back, the way its sale was paid, and the value of the stock it took back.
#[derive(db::FromRow)]
struct Refund {
    created_at: Timestamp,
    /// Who made the sale it took back from.
    sold_by: u64,
    payment_method: PaymentMethod,
    /// The sale's, since a sale paid partly in cash pays back in cash.
    cash_part: u32,
    refund: u32,
    tax: u32,
    /// Plus, like the stock it put back.
    stock_value: i64,
}

impl Refund {
    /// Returns made during `days`, which count on the day they were made. `cashier` narrows them to
    /// the ones that cashier recorded.
    async fn during(days: StoreDays, cashier: Option<&User>) -> laravel::Result<Vec<Refund>> {
        db::table("sale_returns")
            .join("sales", SaleReturn::sale_id.eq(Sale::id))
            .join("sale_return_items", SaleReturnItem::sale_return_id.eq(SaleReturn::id))
            .filter(days.include(SaleReturn::created_at)?)
            .when_some(cashier, |query, cashier| {
                query.filter(SaleReturn::user_id.eq(cashier.id))
            })
            .select([
                "sale_returns.created_at",
                "sales.user_id as sold_by",
                "sales.payment_method",
                "sales.cash_part",
                "sale_returns.refund",
                "sale_returns.tax",
            ])
            .add_select([SaleReturnItem::cost.sum().alias("stock_value")])
            .group_by([SaleReturn::id])
            .get()
            .await
    }

    /// The way the sale was paid, or cash when any of it was paid in cash, like `Sale::refunds_in_cash`.
    fn paid_back_by(&self) -> PaymentMethod {
        match self.cash_part {
            0 => self.payment_method,
            _ => PaymentMethod::Cash,
        }
    }
}

/// Money in by method, from sales, bon paid off, and order deposits, less what returns paid back. Bon is
/// sold but not paid yet, so it isn't money in. A deposit is money in on the day it's paid, and sold on
/// the day it's picked up.
#[derive(Default, Serialize)]
pub struct PaymentTotals {
    cash: i64,
    qris: i64,
    transfer: i64,
    bon: i64,
    /// Bon paid off, already counted in its method.
    bon_paid: i64,
    /// Order deposits paid, already counted in their method.
    deposits: i64,
    /// What orders picked up had paid before as deposits, so it isn't money in again.
    deposits_used: i64,
    /// Paid back for returns in cash, QRIS, or transfer, already taken off their method.
    refunds: i64,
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
        // A cancelled order's deposit still came in that day, whatever became of it later.
        let orders = Order::query()
            .filter(Order::deposit.gt(0))
            .filter(days.include(Order::created_at)?)
            .when_some(cashier, |query, cashier| query.filter(Order::user_id.eq(cashier.id)))
            .get()
            .await?;
        let mut totals = PaymentTotals::default();

        for sale in sales {
            let cash_part = i64::from(sale.cash_part);
            totals.cash += cash_part;
            *totals.of_method(sale.payment_method) += i64::from(sale.total) - i64::from(sale.deposit) - cash_part;
            totals.deposits_used += i64::from(sale.deposit);
        }
        for payment in &debt_payments {
            *totals.of_method(payment.payment_method) += i64::from(payment.amount);
            totals.bon_paid += i64::from(payment.amount);
        }
        for order in &orders {
            if let Some(method) = order.deposit_method {
                *totals.of_method(method) += i64::from(order.deposit);
                totals.deposits += i64::from(order.deposit);
            }
        }
        for refund in &Refund::during(days, cashier).await? {
            let method = refund.paid_back_by();
            *totals.of_method(method) -= i64::from(refund.refund);
            if method != PaymentMethod::Bon {
                totals.refunds += i64::from(refund.refund);
            }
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
/// corrected by what stock counts found missing or extra, minus what the store paid from the drawer, and
/// plus the deposits it kept from cancelled orders. A return takes its refund off the sales, its tax off
/// the tax, and its fruit off the cost, on the day it was made.
#[derive(Default, Serialize)]
pub struct Earnings {
    transactions: u32,
    /// Already less the returns.
    sales: i64,
    /// Paid back for fruit customers returned.
    returns: i64,
    tax: i64,
    cost: i64,
    discarded: i64,
    /// Minus when counts found less fruit than recorded, plus when they found more.
    stock_difference: i64,
    /// Plastic bags, ice, parking, and the like, paid from the drawer.
    store_costs: i64,
    /// Deposits the store kept from cancelled orders.
    forfeited_deposits: i64,
    /// Ongkir of delivered orders: no fruit sold, but profit.
    shipping_fees: i64,
    profit: i64,
}

impl Earnings {
    pub fn total(days: &BTreeMap<Date, Earnings>) -> Earnings {
        let mut total = Earnings::default();
        for day in days.values() {
            total.add(day);
        }

        total
    }

    /// The days' earnings added up by month, each under the month's first day.
    pub fn by_month(days: &BTreeMap<Date, Earnings>) -> BTreeMap<Date, Earnings> {
        let mut months: BTreeMap<Date, Earnings> = BTreeMap::new();
        for (date, day) in days {
            months.entry(date.first_of_month()).or_default().add(day);
        }

        months
    }

    fn add(&mut self, other: &Earnings) {
        self.transactions += other.transactions;
        self.sales += other.sales;
        self.returns += other.returns;
        self.tax += other.tax;
        self.cost += other.cost;
        self.discarded += other.discarded;
        self.stock_difference += other.stock_difference;
        self.store_costs += other.store_costs;
        self.forfeited_deposits += other.forfeited_deposits;
        self.shipping_fees += other.shipping_fees;
        self.profit += other.profit;
    }

    fn add_sale(&mut self, sale: &ValidSale) {
        self.transactions += 1;
        self.sales += sale.sold();
        self.shipping_fees += i64::from(sale.shipping_fee);
        self.tax += i64::from(sale.tax);
        self.cost -= sale.stock_value;
        self.profit += i64::from(sale.total) - i64::from(sale.tax) + sale.stock_value;
    }

    fn add_return(&mut self, refund: &Refund) {
        self.sales -= i64::from(refund.refund);
        self.returns += i64::from(refund.refund);
        self.tax -= i64::from(refund.tax);
        self.cost -= refund.stock_value;
        self.profit -= i64::from(refund.refund) - i64::from(refund.tax) - refund.stock_value;
    }

    fn add_movement(&mut self, movement: &StockMovement) {
        match movement.kind {
            MovementKind::Opname => self.stock_difference += movement.cost,
            _ => self.discarded -= movement.cost,
        }
        self.profit += movement.cost;
    }

    fn add_store_cost(&mut self, cash_out: &CashOut) {
        self.store_costs += i64::from(cash_out.amount);
        self.profit -= i64::from(cash_out.amount);
    }

    fn add_forfeited_deposit(&mut self, order: &Order) {
        self.forfeited_deposits += i64::from(order.deposit);
        self.profit += i64::from(order.deposit);
    }
}

/// Earnings of each store day that sold fruit, took it back, threw it away, counted stock, or paid store costs.
pub async fn earnings_by_day(days: StoreDays, sales: &[ValidSale]) -> laravel::Result<BTreeMap<Date, Earnings>> {
    let movements = profit_movements(days).await?;
    let mut earnings: BTreeMap<Date, Earnings> = BTreeMap::new();

    for cash_out in &store_costs(days).await? {
        earnings
            .entry(store_date(cash_out.created_at)?)
            .or_default()
            .add_store_cost(cash_out);
    }
    for order in &forfeited_deposits(days).await? {
        let cancelled_at = order.cancelled_at.expect("a forfeited deposit's order was cancelled");
        earnings
            .entry(store_date(cancelled_at)?)
            .or_default()
            .add_forfeited_deposit(order);
    }

    for sale in sales {
        earnings.entry(store_date(sale.created_at)?).or_default().add_sale(sale);
    }
    for refund in &Refund::during(days, None).await? {
        earnings
            .entry(store_date(refund.created_at)?)
            .or_default()
            .add_return(refund);
    }
    for movement in &movements {
        earnings
            .entry(store_date(movement.created_at)?)
            .or_default()
            .add_movement(movement);
    }

    Ok(earnings)
}

/// Money the store spent from the drawer, unless the cash out was cancelled.
async fn store_costs(days: StoreDays) -> laravel::Result<Vec<CashOut>> {
    CashOut::query()
        .filter(CashOut::kind.eq(CashOutKind::BiayaToko))
        .filter(CashOut::cancelled_at.is_null())
        .filter(days.include(CashOut::created_at)?)
        .get()
        .await
}

/// Deposits kept from orders cancelled during `days`.
async fn forfeited_deposits(days: StoreDays) -> laravel::Result<Vec<Order>> {
    Order::query()
        .filter(Order::deposit_outcome.eq(DepositOutcome::Hangus))
        .filter(days.include(Order::cancelled_at)?)
        .get()
        .await
}

/// Stock changes outside sales that change profit: fruit thrown away, unless the discard was
/// cancelled, and what stock counts found.
async fn profit_movements(days: StoreDays) -> laravel::Result<Vec<StockMovement>> {
    StockMovement::query()
        .filter(StockMovement::kind.is_in([MovementKind::Terbuang, MovementKind::Opname]))
        .filter(StockMovement::cancelled_at.is_null())
        .filter(days.include(StockMovement::created_at)?)
        .get()
        .await
}

/// What one product added to profit: its sales after discounts and returns and without tax, minus the cost
/// of what it sold and didn't get back, the fruit thrown away, and what stock counts found missing.
#[derive(Serialize)]
pub struct ProductEarnings {
    product_id: u64,
    product_name: String,
    sell_by: SellBy,
    /// Grams or paket.
    sold: i64,
    /// Grams or paket of `sold` that went at obral.
    markdown_sold: i64,
    sales: i64,
    cost: i64,
    /// Grams or paket.
    discarded_quantity: i64,
    discarded: i64,
    /// Minus when counts found less fruit than recorded, plus when they found more.
    stock_difference: i64,
    profit: i64,
}

#[derive(db::FromRow)]
struct ProductSales {
    product_id: u64,
    quantity: i64,
    sales: i64,
}

#[derive(db::FromRow)]
struct ProductCost {
    product_id: u64,
    cost: i64,
}

/// What came back of one product, with what its lines dropped by and the value of its stock.
#[derive(db::FromRow)]
struct ProductReturns {
    product_id: u64,
    quantity: i64,
    sales: i64,
    cost: i64,
}

impl ProductEarnings {
    /// Products that sold, came back, lost fruit, or were counted during `days`, most profitable first.
    /// Sales round their totals to Rp500, which belongs to no product.
    pub async fn during(days: StoreDays) -> laravel::Result<Vec<ProductEarnings>> {
        let products: HashMap<u64, Product> = Product::query()
            .get()
            .await?
            .into_iter()
            .map(|product| (product.id, product))
            .collect();
        let mut by_product: HashMap<u64, ProductEarnings> = HashMap::new();

        for row in ProductSales::during(days).await? {
            product_entry(&mut by_product, &products, row.product_id).add_sales(&row);
        }
        for row in ProductCost::during(days).await? {
            product_entry(&mut by_product, &products, row.product_id).add_cost(&row);
        }
        for row in ProductReturns::during(days).await? {
            product_entry(&mut by_product, &products, row.product_id).add_returns(&row);
        }
        for row in ProductSales::on_markdown_during(days).await? {
            product_entry(&mut by_product, &products, row.product_id).markdown_sold += row.quantity;
        }
        for row in ProductReturns::on_markdown_during(days).await? {
            product_entry(&mut by_product, &products, row.product_id).markdown_sold -= row.quantity;
        }
        for movement in profit_movements(days).await? {
            product_entry(&mut by_product, &products, movement.product_id).add_movement(&movement);
        }

        let mut earnings: Vec<ProductEarnings> = by_product.into_values().collect();
        earnings.sort_by(|first, second| {
            second
                .profit
                .cmp(&first.profit)
                .then_with(|| first.product_name.cmp(&second.product_name))
        });

        Ok(earnings)
    }

    fn new(product: &Product) -> ProductEarnings {
        ProductEarnings {
            product_id: product.id,
            product_name: product.name.clone(),
            sell_by: product.sell_by,
            sold: 0,
            markdown_sold: 0,
            sales: 0,
            cost: 0,
            discarded_quantity: 0,
            discarded: 0,
            stock_difference: 0,
            profit: 0,
        }
    }

    fn add_sales(&mut self, row: &ProductSales) {
        self.sold += row.quantity;
        self.sales += row.sales;
        self.profit += row.sales;
    }

    /// `row.cost` is minus, like the stock it took.
    fn add_cost(&mut self, row: &ProductCost) {
        self.cost -= row.cost;
        self.profit += row.cost;
    }

    fn add_returns(&mut self, row: &ProductReturns) {
        self.sold -= row.quantity;
        self.sales -= row.sales;
        self.cost -= row.cost;
        self.profit -= row.sales - row.cost;
    }

    fn add_movement(&mut self, movement: &StockMovement) {
        match movement.kind {
            MovementKind::Opname => self.stock_difference += movement.cost,
            _ => {
                self.discarded_quantity -= movement.quantity;
                self.discarded -= movement.cost;
            }
        }
        self.profit += movement.cost;
    }
}

fn product_entry<'a>(
    by_product: &'a mut HashMap<u64, ProductEarnings>,
    products: &HashMap<u64, Product>,
    product_id: u64,
) -> &'a mut ProductEarnings {
    by_product
        .entry(product_id)
        .or_insert_with(|| ProductEarnings::new(&products[&product_id]))
}

impl ProductSales {
    async fn during(days: StoreDays) -> laravel::Result<Vec<ProductSales>> {
        Self::lines(days)?.get().await
    }

    async fn on_markdown_during(days: StoreDays) -> laravel::Result<Vec<ProductSales>> {
        Self::lines(days)?.filter(SaleItem::is_markdown.eq(true)).get().await
    }

    /// Lines of sales that weren't voided, after their discounts.
    fn lines(days: StoreDays) -> laravel::Result<db::Builder> {
        Ok(db::table("sale_items")
            .join("sales", SaleItem::sale_id.eq(Sale::id))
            .filter(Sale::voided_at.is_null())
            .filter(days.include(Sale::created_at)?)
            .select(["sale_items.product_id"])
            .add_select([
                SaleItem::quantity.sum().alias("quantity"),
                SaleItem::subtotal.sum().alias("sales"),
            ])
            .group_by([SaleItem::product_id]))
    }
}

impl ProductReturns {
    async fn during(days: StoreDays) -> laravel::Result<Vec<ProductReturns>> {
        Self::lines(days)?.get().await
    }

    async fn on_markdown_during(days: StoreDays) -> laravel::Result<Vec<ProductReturns>> {
        Self::lines(days)?.filter(SaleItem::is_markdown.eq(true)).get().await
    }

    /// Lines returned during `days`, by the product their sale item sold.
    fn lines(days: StoreDays) -> laravel::Result<db::Builder> {
        Ok(db::table("sale_return_items")
            .join("sale_returns", SaleReturnItem::sale_return_id.eq(SaleReturn::id))
            .join("sale_items", SaleReturnItem::sale_item_id.eq(SaleItem::id))
            .filter(days.include(SaleReturn::created_at)?)
            .select(["sale_items.product_id"])
            .add_select([
                SaleReturnItem::quantity.sum().alias("quantity"),
                SaleReturnItem::subtotal.sum().alias("sales"),
                SaleReturnItem::cost.sum().alias("cost"),
            ])
            .group_by([SaleItem::product_id]))
    }
}

impl ProductCost {
    /// Value of the stock that sales which weren't voided took, as `ValidSale` counts it.
    async fn during(days: StoreDays) -> laravel::Result<Vec<ProductCost>> {
        db::table("stock_movements")
            .join("sales", StockMovement::sale_id.eq(Sale::id))
            .filter(StockMovement::kind.eq(MovementKind::Terjual))
            .filter(Sale::voided_at.is_null())
            .filter(days.include(Sale::created_at)?)
            .select(["stock_movements.product_id"])
            .add_select([StockMovement::cost.sum().alias("cost")])
            .group_by([StockMovement::product_id])
            .get()
            .await
    }
}

/// Store days, today included, whose stock in pemilik compare suppliers by. Older prices say little
/// about today's market.
const SUPPLIER_PRICE_DAYS: i64 = 30;

/// A product, what its last stock in cost per kg or paket, and what each supplier asked lately. Market
/// prices change by the day, so pemilik price against them as well as against the average cost.
#[derive(Serialize)]
pub struct PricedProduct {
    #[serde(flatten)]
    product: Product,
    last_purchase: Option<LastPurchase>,
    /// Each supplier's latest price of those days, cheapest first.
    supplier_prices: Vec<SupplierPrice>,
}

/// What the fruit cost by the time it was in the store, ongkos angkut included.
#[derive(Serialize)]
pub struct LastPurchase {
    unit_cost: i64,
    includes_transport: bool,
    bought_at: Timestamp,
}

#[derive(Serialize)]
pub struct SupplierPrice {
    supplier_name: String,
    unit_cost: i64,
    bought_at: Timestamp,
}

#[derive(db::FromRow)]
struct LatestStockIn {
    id: u64,
}

impl PricedProduct {
    pub async fn of(products: Vec<Product>, today: Date) -> laravel::Result<Vec<PricedProduct>> {
        let mut last_stock_in = last_stock_in().await?;
        let mut supplier_stock_in = supplier_stock_in(today).await?;

        Ok(products
            .into_iter()
            .map(|product| PricedProduct {
                last_purchase: last_stock_in.remove(&product.id).map(|movement| LastPurchase {
                    unit_cost: product
                        .unit_cost_of(movement.cost + i64::from(movement.transport_cost), movement.quantity),
                    includes_transport: movement.transport_cost > 0,
                    bought_at: movement.created_at,
                }),
                supplier_prices: SupplierPrice::of(&product, supplier_stock_in.remove(&product.id).unwrap_or_default()),
                product,
            })
            .collect())
    }
}

impl SupplierPrice {
    fn of(product: &Product, entries: Vec<StockMovement>) -> Vec<SupplierPrice> {
        let mut prices: Vec<SupplierPrice> = entries
            .into_iter()
            .map(|entry| SupplierPrice {
                supplier_name: entry.supplier_name.expect("a stock entry keeps its supplier's name"),
                unit_cost: product.unit_cost_of(entry.cost, entry.quantity),
                bought_at: entry.created_at,
            })
            .collect();
        prices.sort_by(|first, second| {
            first
                .unit_cost
                .cmp(&second.unit_cost)
                .then_with(|| first.supplier_name.cmp(&second.supplier_name))
        });

        prices
    }
}

/// Each product's latest stock in that wasn't cancelled, by product.
async fn last_stock_in() -> laravel::Result<HashMap<u64, StockMovement>> {
    let latest: Vec<LatestStockIn> = db::table("stock_movements")
        .filter(StockMovement::kind.eq(MovementKind::Masuk))
        .filter(StockMovement::cancelled_at.is_null())
        .select([StockMovement::id.max().alias("id")])
        .group_by([StockMovement::product_id])
        .get()
        .await?;
    let movements = StockMovement::query()
        .filter(StockMovement::id.is_in(latest.iter().map(|row| row.id)))
        .get()
        .await?;

    Ok(movements
        .into_iter()
        .map(|movement| (movement.product_id, movement))
        .collect())
}

/// Each supplier's latest stock in of each product that wasn't cancelled, during the last
/// `SUPPLIER_PRICE_DAYS`, by product.
async fn supplier_stock_in(today: Date) -> laravel::Result<HashMap<u64, Vec<StockMovement>>> {
    let days = StoreDays {
        first: today.checked_sub((SUPPLIER_PRICE_DAYS - 1).days())?,
        last: today,
    };
    let latest: Vec<LatestStockIn> = db::table("stock_movements")
        .filter(StockMovement::kind.eq(MovementKind::Masuk))
        .filter(StockMovement::cancelled_at.is_null())
        .filter(StockMovement::supplier_id.is_not_null())
        .filter(days.include(StockMovement::created_at)?)
        .select([StockMovement::id.max().alias("id")])
        .group_by(["product_id", "supplier_id"])
        .get()
        .await?;
    let movements = StockMovement::query()
        .filter(StockMovement::id.is_in(latest.iter().map(|row| row.id)))
        .get()
        .await?;
    let mut by_product: HashMap<u64, Vec<StockMovement>> = HashMap::new();

    for movement in movements {
        by_product.entry(movement.product_id).or_default().push(movement);
    }

    Ok(by_product)
}

/// Full store days whose sales and packing set the pace a product's stock runs out at.
const USAGE_DAYS: i64 = 7;

/// A product, how long its stock lasts at the pace of the last full store days, and how old it is.
#[derive(Serialize)]
pub struct ProductStock {
    #[serde(flatten)]
    product: Product,
    /// Grams or paket sold, and used for packing, during those days.
    used_last_week: i64,
    /// Whole days the stock lasts at that pace. `None` without use, below zero, or when no longer sold.
    days_left: Option<i64>,
    /// Lasts fewer days than the store's settings allow.
    is_running_out: bool,
    /// How old its oldest stock is. `None` without stock, or when no longer sold.
    stock_age: Option<StockAge>,
    /// Kept as many days as it stays fresh, or more.
    is_aging: bool,
}

impl ProductStock {
    /// `today` isn't over yet, so the pace comes from the days before it.
    pub async fn of(products: Vec<Product>, today: Date) -> laravel::Result<Vec<ProductStock>> {
        let last_week = StoreDays {
            first: today.checked_sub(USAGE_DAYS.days())?,
            last: today.yesterday()?,
        };
        let used = used_during(last_week).await?;
        let reminder_days = Settings::current().await?.stock_reminder_days;
        let mut ages = StockAge::of(&products, today).await?;

        Ok(products
            .into_iter()
            .map(|product| {
                let used_last_week = used.get(&product.id).copied().unwrap_or(0);
                let days_left = days_left(&product, used_last_week);
                let stock_age = ages.remove(&product.id);

                ProductStock {
                    used_last_week,
                    days_left,
                    is_running_out: is_running_out(days_left, reminder_days),
                    is_aging: is_aging(stock_age.as_ref(), product.shelf_life_days),
                    stock_age,
                    product,
                }
            })
            .collect())
    }

    /// Active products about to run out, the soonest first.
    pub async fn running_out(today: Date) -> laravel::Result<Vec<ProductStock>> {
        let mut running_out: Vec<ProductStock> = ProductStock::of(Product::active().await?, today)
            .await?
            .into_iter()
            .filter(|product| product.is_running_out)
            .collect();
        running_out.sort_by_key(|product| product.days_left);

        Ok(running_out)
    }

    /// Active products kept as many days as they stay fresh, the oldest first.
    pub async fn aging(today: Date) -> laravel::Result<Vec<ProductStock>> {
        let mut aging: Vec<ProductStock> = ProductStock::of(Product::active().await?, today)
            .await?
            .into_iter()
            .filter(|product| product.is_aging)
            .collect();
        aging.sort_by_key(|product| Reverse(product.stock_age.as_ref().map(|age| age.days)));

        Ok(aging)
    }
}

/// Store days back that stock is traced to the arrivals it came with. Fruit doesn't last longer.
const AGE_TRACE_DAYS: i64 = 30;

/// How old a product's oldest stock is, taking the stock left as the latest to arrive, since the
/// oldest sells first.
#[derive(Serialize)]
pub struct StockAge {
    /// Store days since the oldest stock still left arrived.
    pub days: i64,
    /// Grams or paket left of it.
    pub quantity: i64,
    /// More is left than every arrival traced brought, so that part is older than `days`.
    pub is_older: bool,
}

impl StockAge {
    /// Ages by product, for the active ones with stock. Stock arrives as stock entries and the paket
    /// of packings, neither cancelled, less what of them went back to the supplier. Returns, recounts,
    /// and cancelled discards bring back stock that was here already.
    pub async fn of(products: &[Product], today: Date) -> laravel::Result<HashMap<u64, StockAge>> {
        let with_stock: Vec<&Product> = products
            .iter()
            .filter(|product| product.is_active && product.stock > 0)
            .collect();
        let traced = StoreDays {
            first: today.checked_sub(AGE_TRACE_DAYS.days())?,
            last: today,
        };
        let mut arrivals = StockMovement::query()
            .filter(StockMovement::product_id.is_in(with_stock.iter().map(|product| product.id)))
            .filter(StockMovement::kind.is_in([MovementKind::Masuk, MovementKind::Packing]))
            .filter(StockMovement::quantity.gt(0))
            .filter(StockMovement::cancelled_at.is_null())
            .filter(traced.include(StockMovement::created_at)?)
            .order_by(StockMovement::id.desc())
            .get()
            .await?;
        take_off_supplier_returns(&mut arrivals).await?;
        let mut by_product: HashMap<u64, Vec<StockMovement>> = HashMap::new();
        for arrival in arrivals.into_iter().filter(|arrival| arrival.quantity > 0) {
            by_product.entry(arrival.product_id).or_default().push(arrival);
        }

        with_stock
            .into_iter()
            .map(|product| {
                let newest_first = by_product.get(&product.id).map_or(&[][..], Vec::as_slice);
                Ok((product.id, StockAge::left_from(product.stock, newest_first, today)?))
            })
            .collect()
    }

    fn left_from(stock: i64, newest_first: &[StockMovement], today: Date) -> laravel::Result<StockAge> {
        let mut left = stock;
        for arrival in newest_first {
            if arrival.quantity >= left {
                return Ok(StockAge {
                    days: store_days_since(arrival.created_at, today)?,
                    quantity: left,
                    is_older: false,
                });
            }
            left -= arrival.quantity;
        }

        let days = match newest_first.last() {
            Some(oldest) => store_days_since(oldest.created_at, today)?,
            None => AGE_TRACE_DAYS,
        };

        Ok(StockAge {
            days,
            quantity: left,
            is_older: true,
        })
    }
}

/// Takes fruit given back to suppliers, in returns that weren't cancelled, off the stock entries it
/// came in on.
async fn take_off_supplier_returns(arrivals: &mut [StockMovement]) -> laravel::Result<()> {
    let returns = StockMovement::query()
        .filter(StockMovement::stock_entry_id.is_in(arrivals.iter().map(|arrival| arrival.id)))
        .filter(StockMovement::cancelled_at.is_null())
        .get()
        .await?;

    for supplier_return in returns {
        if let Some(arrival) = arrivals
            .iter_mut()
            .find(|arrival| supplier_return.stock_entry_id == Some(arrival.id))
        {
            arrival.quantity += supplier_return.quantity;
        }
    }

    Ok(())
}

/// Stock as old as the days a product stays fresh. Without a limit, nothing is.
fn is_aging(stock_age: Option<&StockAge>, shelf_life_days: Option<u32>) -> bool {
    match (stock_age, shelf_life_days) {
        (Some(age), Some(limit)) => age.days >= i64::from(limit),
        _ => false,
    }
}

/// Grams or paket each product sold in sales that weren't voided, or gave to packings that weren't
/// cancelled, during `days`.
async fn used_during(days: StoreDays) -> laravel::Result<HashMap<u64, i64>> {
    let mut used: HashMap<u64, i64> = ProductSales::during(days)
        .await?
        .into_iter()
        .map(|row| (row.product_id, row.quantity))
        .collect();
    let packed = StockMovement::query()
        .filter(StockMovement::kind.eq(MovementKind::Packing))
        .filter(StockMovement::quantity.lt(0))
        .filter(StockMovement::cancelled_at.is_null())
        .filter(days.include(StockMovement::created_at)?)
        .get()
        .await?;

    for movement in packed {
        *used.entry(movement.product_id).or_default() -= movement.quantity;
    }

    Ok(used)
}

/// Stock below zero is already flagged on its own, and a product nobody sells needs no guess.
fn days_left(product: &Product, used_last_week: i64) -> Option<i64> {
    if !product.is_active || product.stock < 0 || used_last_week <= 0 {
        return None;
    }

    Some(product.stock * USAGE_DAYS / used_last_week)
}

/// Lasting fewer days than `reminder_days`. Without a setting, nothing is.
fn is_running_out(days_left: Option<i64>, reminder_days: Option<u32>) -> bool {
    match (days_left, reminder_days) {
        (Some(days), Some(limit)) => days < i64::from(limit),
        _ => false,
    }
}

/// Fruit to buy from one supplier, for the stock to last the days pemilik shop for.
#[derive(Serialize)]
pub struct ShoppingGroup {
    /// `None` for fruit whose latest stock in came from no supplier still active.
    supplier: Option<Supplier>,
    items: Vec<ShoppingItem>,
}

#[derive(Serialize)]
pub struct ShoppingItem {
    #[serde(flatten)]
    product: Product,
    used_last_week: i64,
    /// What the stock lacks to last those days at the pace of the last full store days.
    kilograms: i64,
}

impl ShoppingGroup {
    /// Suppliers by name, then fruit without one. Pakets are left out: they are packed in the store,
    /// and their fruit already counts in the fruit's own pace.
    pub async fn lasting(days: u32, today: Date) -> laravel::Result<Vec<ShoppingGroup>> {
        let fruit = Product::query()
            .filter(Product::is_active.eq(true))
            .filter(Product::sell_by.eq(SellBy::Berat))
            .order_by(Product::name)
            .get()
            .await?;
        let suppliers = last_active_suppliers().await?;
        let mut groups: Vec<ShoppingGroup> = Vec::new();

        for stock in ProductStock::of(fruit, today).await? {
            let Some(kilograms) = kilograms_to_buy(&stock.product, stock.used_last_week, days) else {
                continue;
            };
            let supplier = suppliers.get(&stock.product.id);
            let item = ShoppingItem {
                kilograms,
                used_last_week: stock.used_last_week,
                product: stock.product,
            };
            ShoppingGroup::add(&mut groups, supplier, item);
        }
        groups.sort_by(|group, other| group.order().cmp(&other.order()));

        Ok(groups)
    }

    fn add(groups: &mut Vec<ShoppingGroup>, supplier: Option<&Supplier>, item: ShoppingItem) {
        let supplier_id = supplier.map(|supplier| supplier.id);
        match groups.iter_mut().find(|group| group.supplier_id() == supplier_id) {
            Some(group) => group.items.push(item),
            None => groups.push(ShoppingGroup {
                supplier: supplier.cloned(),
                items: vec![item],
            }),
        }
    }

    fn supplier_id(&self) -> Option<u64> {
        self.supplier.as_ref().map(|supplier| supplier.id)
    }

    /// Without a supplier sorts last.
    fn order(&self) -> (bool, Option<&str>) {
        (
            self.supplier.is_none(),
            self.supplier.as_ref().map(|supplier| supplier.name.as_str()),
        )
    }
}

/// The supplier of each product's latest stock in, while that supplier is still active.
async fn last_active_suppliers() -> laravel::Result<HashMap<u64, Supplier>> {
    let last_stock_in = last_stock_in().await?;
    let suppliers: HashMap<u64, Supplier> = Supplier::query()
        .filter(Supplier::is_active.eq(true))
        .filter(Supplier::id.is_in(last_stock_in.values().filter_map(|entry| entry.supplier_id)))
        .get()
        .await?
        .into_iter()
        .map(|supplier| (supplier.id, supplier))
        .collect();

    Ok(last_stock_in
        .into_iter()
        .filter_map(|(product_id, entry)| Some((product_id, suppliers.get(&entry.supplier_id?)?.clone())))
        .collect())
}

/// Rounded up to whole kilograms, the way fruit is bought. Stock below zero counts as none left.
fn kilograms_to_buy(product: &Product, used_last_week: i64, days: u32) -> Option<i64> {
    let needed = divide_rounding_up(used_last_week * i64::from(days), USAGE_DAYS);
    let missing = needed - product.stock.max(0);
    if missing <= 0 {
        return None;
    }

    Some(divide_rounding_up(missing, GRAMS_PER_KG))
}

/// For an `amount` of zero or more.
fn divide_rounding_up(amount: i64, by: i64) -> i64 {
    (amount + by - 1) / by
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

/// When in the store's day (WIB) the sales of a report came, to see the busy hours.
#[derive(Serialize)]
pub struct HourlySales {
    /// From the first hour that sold to the last, the quiet hours between them included.
    hours: Vec<HourSales>,
    /// Days that sold anything, which the hours of a week or a month are averaged over.
    open_days: usize,
}

#[derive(Serialize)]
pub struct HourSales {
    /// 8 is 08.00 to 08.59.
    hour: i8,
    transactions: u32,
    /// Counted like the report's sales, before returns, since the hours show when customers came.
    sales: i64,
}

impl HourlySales {
    /// `sales` are the valid sales of the report, which the caller already has.
    pub fn of(sales: &[ValidSale]) -> laravel::Result<HourlySales> {
        let mut by_hour: BTreeMap<i8, HourSales> = BTreeMap::new();
        let mut open_days: BTreeSet<Date> = BTreeSet::new();

        for sale in sales {
            let time = sale.created_at.in_tz(STORE_TIMEZONE)?;
            open_days.insert(time.date());
            by_hour
                .entry(time.hour())
                .or_insert_with(|| HourSales::quiet(time.hour()))
                .add(sale);
        }

        Ok(HourlySales {
            hours: with_quiet_hours(by_hour),
            open_days: open_days.len(),
        })
    }
}

impl HourSales {
    fn quiet(hour: i8) -> HourSales {
        HourSales {
            hour,
            transactions: 0,
            sales: 0,
        }
    }

    fn add(&mut self, sale: &ValidSale) {
        self.transactions += 1;
        self.sales += sale.sold();
    }
}

fn with_quiet_hours(mut by_hour: BTreeMap<i8, HourSales>) -> Vec<HourSales> {
    let (Some(&first), Some(&last)) = (by_hour.keys().next(), by_hour.keys().next_back()) else {
        return Vec::new();
    };

    (first..=last)
        .map(|hour| by_hour.remove(&hour).unwrap_or_else(|| HourSales::quiet(hour)))
        .collect()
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

/// Discounts and potongan on sales that weren't voided, which those sales already left out of their totals.
pub async fn discounts(days: StoreDays) -> laravel::Result<i64> {
    let line_discounts = discount_sum(days, SaleItem::discount).await?;
    let cart_discounts = discount_sum(days, SaleItem::cart_discount).await?;

    Ok(line_discounts + cart_discounts)
}

async fn discount_sum(days: StoreDays, column: Column<SaleItem, u32>) -> laravel::Result<i64> {
    let total: Option<i64> = db::table("sale_items")
        .join("sales", SaleItem::sale_id.eq(Sale::id))
        .filter(Sale::voided_at.is_null())
        .filter(days.include(Sale::created_at)?)
        .sum(column)
        .await?;

    Ok(total.unwrap_or(0))
}

/// Wages karyawan were paid and costs paid outside the drawer during some days, each counted on the
/// day it was paid, and the net profit left after them. Profit itself leaves both out.
#[derive(Serialize)]
pub struct NetProfit {
    wages: i64,
    expenses: i64,
    net: i64,
}

impl NetProfit {
    pub async fn during(days: StoreDays, total: &Earnings) -> laravel::Result<NetProfit> {
        let wages = wages_paid(days).await?;
        let expenses = expenses_paid(days).await?;

        Ok(NetProfit {
            wages,
            expenses,
            net: total.profit - wages - expenses,
        })
    }
}

/// With the kasbon they took off, which karyawan had in hand already as part of their wages.
async fn wages_paid(days: StoreDays) -> laravel::Result<i64> {
    let payrolls = Payroll::query()
        .filter(days.include(Payroll::created_at)?)
        .filter(Payroll::cancelled_at.is_null())
        .get()
        .await?;

    Ok(payrolls.iter().map(Payroll::wages).sum())
}

/// Costs paid outside the drawer during `days` and not cancelled.
pub async fn expenses_paid(days: StoreDays) -> laravel::Result<i64> {
    let paid: Option<i64> = Expense::query()
        .filter(days.include_day(Expense::paid_on))
        .filter(Expense::cancelled_at.is_null())
        .sum(Expense::amount)
        .await?;

    Ok(paid.unwrap_or(0))
}

fn store_date(time: Timestamp) -> laravel::Result<Date> {
    Ok(time.in_tz(STORE_TIMEZONE)?.date())
}

/// A stock change someone typed in: stock in, fruit thrown away, packing, fruit returned to its
/// supplier, the cancelling of any of them, or a stock count.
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
                MovementKind::BatalMasuk,
                MovementKind::Terbuang,
                MovementKind::BatalTerbuang,
                MovementKind::Packing,
                MovementKind::BatalPacking,
                MovementKind::Opname,
                MovementKind::ReturPemasok,
                MovementKind::BatalReturPemasok,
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

/// Stock that came in, and who recorded it.
#[derive(db::FromRow, Serialize)]
pub struct StockEntry {
    id: u64,
    quantity: i64,
    cost: i64,
    transport_cost: u32,
    supplier_name: Option<String>,
    on_credit: bool,
    cancelled_at: Option<Timestamp>,
    created_at: Timestamp,
    product_name: String,
    sell_by: SellBy,
    user_name: String,
}

impl StockEntry {
    /// Stock that came in during `days`, cancelled or not, newest first. `recorded_by` narrows it to
    /// what one person recorded.
    pub async fn during(days: StoreDays, recorded_by: Option<&User>) -> laravel::Result<Vec<StockEntry>> {
        let mut condition = days.include(StockMovement::created_at)?;
        if let Some(user) = recorded_by {
            condition &= StockMovement::user_id.eq(user.id);
        }

        StockEntry::matching(condition).await
    }

    pub async fn of(entry: &StockMovement) -> laravel::Result<StockEntry> {
        StockEntry::matching(StockMovement::id.eq(entry.id))
            .await?
            .pop()
            .or_abort(404)
    }

    async fn matching(condition: Condition) -> laravel::Result<Vec<StockEntry>> {
        db::table("stock_movements")
            .join("products", Product::id.eq(StockMovement::product_id))
            .join("users", User::id.eq(StockMovement::user_id))
            .filter(StockMovement::kind.eq(MovementKind::Masuk))
            .filter(condition)
            .select([
                "stock_movements.*",
                "products.name as product_name",
                "products.sell_by",
                "users.name as user_name",
            ])
            .order_by(StockMovement::id.desc())
            .get()
            .await
    }
}

/// Fruit thrown away, and who recorded it. `quantity` and `cost` are minus, as stored.
#[derive(db::FromRow, Serialize)]
pub struct StockLoss {
    id: u64,
    quantity: i64,
    cost: i64,
    #[db(rename = "note")]
    reason: String,
    cancelled_at: Option<Timestamp>,
    created_at: Timestamp,
    product_name: String,
    sell_by: SellBy,
    user_name: String,
}

impl StockLoss {
    /// Fruit thrown away during `days`, cancelled or not, newest first. `recorded_by` narrows it to
    /// what one person recorded.
    pub async fn during(days: StoreDays, recorded_by: Option<&User>) -> laravel::Result<Vec<StockLoss>> {
        let mut condition = days.include(StockMovement::created_at)?;
        if let Some(user) = recorded_by {
            condition &= StockMovement::user_id.eq(user.id);
        }

        StockLoss::matching(condition).await
    }

    pub async fn of(loss: &StockMovement) -> laravel::Result<StockLoss> {
        StockLoss::matching(StockMovement::id.eq(loss.id))
            .await?
            .pop()
            .or_abort(404)
    }

    async fn matching(condition: Condition) -> laravel::Result<Vec<StockLoss>> {
        db::table("stock_movements")
            .join("products", Product::id.eq(StockMovement::product_id))
            .join("users", User::id.eq(StockMovement::user_id))
            .filter(StockMovement::kind.eq(MovementKind::Terbuang))
            .filter(condition)
            .select([
                "stock_movements.*",
                "products.name as product_name",
                "products.sell_by",
                "users.name as user_name",
            ])
            .order_by(StockMovement::id.desc())
            .get()
            .await
    }
}

/// Fruit moved into pakets, and who packed it.
#[derive(Serialize)]
pub struct Packing {
    #[serde(flatten)]
    pakets: PackedPakets,
    fruits: Vec<PackedFruit>,
}

/// The paket's row of a packing: how many pakets it made, and the fruit's cost they took on.
#[derive(db::FromRow, Serialize)]
struct PackedPakets {
    id: u64,
    quantity: i64,
    cost: i64,
    cancelled_at: Option<Timestamp>,
    created_at: Timestamp,
    product_name: String,
    user_name: String,
}

/// One fruit a packing took. `quantity` and `cost` are minus, as stored.
#[derive(db::FromRow, Serialize)]
struct PackedFruit {
    #[serde(skip)]
    packing_id: u64,
    quantity: i64,
    cost: i64,
    product_name: String,
    sell_by: SellBy,
}

impl Packing {
    /// Packings during `days`, cancelled or not, newest first.
    pub async fn during(days: StoreDays) -> laravel::Result<Vec<Packing>> {
        Packing::matching(days.include(StockMovement::created_at)?).await
    }

    pub async fn of(packing: &StockMovement) -> laravel::Result<Packing> {
        Packing::matching(StockMovement::id.eq(packing.id))
            .await?
            .pop()
            .or_abort(404)
    }

    async fn matching(condition: Condition) -> laravel::Result<Vec<Packing>> {
        let pakets: Vec<PackedPakets> = db::table("stock_movements")
            .join("products", Product::id.eq(StockMovement::product_id))
            .join("users", User::id.eq(StockMovement::user_id))
            .filter(StockMovement::kind.eq(MovementKind::Packing))
            .filter(StockMovement::quantity.gt(0))
            .filter(condition)
            .select([
                "stock_movements.*",
                "products.name as product_name",
                "users.name as user_name",
            ])
            .order_by(StockMovement::id.desc())
            .get()
            .await?;
        let mut fruits = PackedFruit::of(&pakets).await?;

        Ok(pakets
            .into_iter()
            .map(|pakets| Packing {
                fruits: fruits.remove(&pakets.id).unwrap_or_default(),
                pakets,
            })
            .collect())
    }
}

impl PackedFruit {
    /// The fruit each packing took, by the id of its paket's row.
    async fn of(pakets: &[PackedPakets]) -> laravel::Result<HashMap<u64, Vec<PackedFruit>>> {
        let packing_ids: Vec<u64> = pakets.iter().map(|packing| packing.id).collect();
        let fruits: Vec<PackedFruit> = db::table("stock_movements")
            .join("products", Product::id.eq(StockMovement::product_id))
            .filter(StockMovement::packing_id.is_in(&packing_ids))
            .select(["stock_movements.*", "products.name as product_name", "products.sell_by"])
            .order_by(StockMovement::id)
            .get()
            .await?;

        let mut by_packing: HashMap<u64, Vec<PackedFruit>> = HashMap::new();
        for fruit in fruits {
            by_packing.entry(fruit.packing_id).or_default().push(fruit);
        }

        Ok(by_packing)
    }
}

/// Money taken out of the drawer, and who took it.
#[derive(db::FromRow, Serialize)]
pub struct CashOutEntry {
    id: u64,
    shift_id: u64,
    #[db(rename = "type")]
    kind: CashOutKind,
    amount: u32,
    note: String,
    cancelled_at: Option<Timestamp>,
    cancel_reason: Option<String>,
    created_at: Timestamp,
    user_name: String,
}

impl CashOutEntry {
    /// Cash taken out during `days`, cancelled or not, oldest first.
    pub async fn during(days: StoreDays) -> laravel::Result<Vec<CashOutEntry>> {
        CashOutEntry::matching(days.include(CashOut::created_at)?).await
    }

    /// Cash taken out of `shift`'s drawer, cancelled or not, oldest first.
    pub async fn from_drawer(shift: &Shift) -> laravel::Result<Vec<CashOutEntry>> {
        CashOutEntry::matching(CashOut::shift_id.eq(shift.id)).await
    }

    pub async fn of(cash_out: &CashOut) -> laravel::Result<CashOutEntry> {
        CashOutEntry::matching(CashOut::id.eq(cash_out.id))
            .await?
            .pop()
            .or_abort(404)
    }

    async fn matching(condition: Condition) -> laravel::Result<Vec<CashOutEntry>> {
        db::table("cash_outs")
            .join("users", User::id.eq(CashOut::user_id))
            .filter(condition)
            .select(["cash_outs.*", "users.name as user_name"])
            .order_by(CashOut::id)
            .get()
            .await
    }
}

/// How many returns to suppliers a page lists, the latest first.
const LISTED_SUPPLIER_RETURNS: u64 = 30;

/// Fruit of a stock entry given back to its supplier, and who recorded it. `quantity` and `cost` are
/// minus, as they left the stock.
#[derive(db::FromRow, Serialize)]
pub struct SupplierReturn {
    id: u64,
    stock_entry_id: u64,
    quantity: i64,
    cost: i64,
    on_credit: bool,
    /// The shift whose drawer took the money back, if any.
    shift_id: Option<u64>,
    note: Option<String>,
    cancelled_at: Option<Timestamp>,
    cancel_reason: Option<String>,
    created_at: Timestamp,
    product_name: String,
    sell_by: SellBy,
    user_name: String,
}

impl SupplierReturn {
    /// What went back of `entry`, cancelled or not.
    pub async fn of(entry: &StockMovement) -> laravel::Result<Vec<SupplierReturn>> {
        SupplierReturn::matching(StockMovement::stock_entry_id.eq(entry.id)).await
    }

    /// What went back to `supplier`, cancelled or not.
    pub async fn to(supplier: &Supplier) -> laravel::Result<Vec<SupplierReturn>> {
        SupplierReturn::matching(
            StockMovement::kind.eq(MovementKind::ReturPemasok) & StockMovement::supplier_id.eq(supplier.id),
        )
        .await
    }

    async fn matching(condition: Condition) -> laravel::Result<Vec<SupplierReturn>> {
        db::table("stock_movements")
            .join("products", Product::id.eq(StockMovement::product_id))
            .join("users", User::id.eq(StockMovement::user_id))
            .filter(condition)
            .select([
                "stock_movements.*",
                "products.name as product_name",
                "products.sell_by",
                "users.name as user_name",
            ])
            .order_by(StockMovement::id.desc())
            .limit(LISTED_SUPPLIER_RETURNS)
            .get()
            .await
    }
}

/// One product's stock over some store days: the stock they started with, each change, and the
/// stock they ended with.
#[derive(Serialize)]
pub struct StockCard {
    opening: i64,
    lines: Vec<StockLine>,
    closing: i64,
}

impl StockCard {
    /// Stock is the sum of every change, so what came before the first day is the opening stock.
    pub async fn of(product: &Product, days: StoreDays) -> laravel::Result<StockCard> {
        let opening = StockMovement::query()
            .filter(StockMovement::product_id.eq(product.id))
            .filter(StockMovement::created_at.lt(days.start()?))
            .sum(StockMovement::quantity)
            .await?
            .unwrap_or_default();
        let movements: Vec<CardMovement> = db::table("stock_movements")
            .join("users", User::id.eq(StockMovement::user_id))
            .filter(StockMovement::product_id.eq(product.id))
            .filter(days.include(StockMovement::created_at)?)
            .select(["stock_movements.*", "users.name as user_name"])
            .order_by(StockMovement::created_at)
            .order_by(StockMovement::id)
            .get()
            .await?;

        let mut card = StockCard {
            opening,
            lines: Vec::new(),
            closing: opening,
        };
        for movement in movements {
            card.add(movement)?;
        }

        Ok(card)
    }

    fn add(&mut self, movement: CardMovement) -> laravel::Result<()> {
        self.closing += movement.quantity;
        let date = store_date(movement.created_at)?;

        match self.lines.last_mut() {
            Some(line) if line.adds_up(&movement, date) => line.add(movement, self.closing),
            _ => self.lines.push(StockLine::new(movement, date, self.closing)),
        }

        Ok(())
    }
}

/// A change to the stock. Sales, or voids, that follow each other on one store day add up into one
/// line, so a busy day stays short while the stock after each line stays exact.
#[derive(Serialize)]
pub struct StockLine {
    kind: MovementKind,
    quantity: i64,
    /// The stock right after this line.
    balance: i64,
    first_at: Timestamp,
    last_at: Timestamp,
    /// How many sales or voids added up, none for other changes.
    transactions: Option<u32>,
    supplier_name: Option<String>,
    /// Kept only while every change in the line has the same note.
    note: Option<String>,
    /// Kept only while the same person recorded every change in the line.
    user_name: Option<String>,
    /// The stock entry a `masuk` line shows, or a `retur_pemasok` line came from, which pemilik may
    /// open to cancel either.
    stock_entry_id: Option<u64>,
    #[serde(skip)]
    date: Date,
    #[serde(skip)]
    sale_id: Option<u64>,
}

impl StockLine {
    fn new(movement: CardMovement, date: Date, balance: i64) -> StockLine {
        let is_sale = matches!(movement.kind, MovementKind::Terjual | MovementKind::Batal);

        StockLine {
            kind: movement.kind,
            quantity: movement.quantity,
            balance,
            first_at: movement.created_at,
            last_at: movement.created_at,
            transactions: is_sale.then_some(1),
            supplier_name: movement.supplier_name,
            note: movement.note,
            user_name: Some(movement.user_name),
            stock_entry_id: match movement.kind {
                MovementKind::Masuk => Some(movement.id),
                MovementKind::ReturPemasok => movement.stock_entry_id,
                _ => None,
            },
            date,
            sale_id: movement.sale_id,
        }
    }

    fn adds_up(&self, movement: &CardMovement, date: Date) -> bool {
        self.transactions.is_some() && self.kind == movement.kind && self.date == date
    }

    fn add(&mut self, movement: CardMovement, balance: i64) {
        // A sale with the same fruit on two lines makes two changes in a row, but one transaction.
        if let Some(transactions) = &mut self.transactions
            && movement.sale_id != self.sale_id
        {
            *transactions += 1;
        }
        self.quantity += movement.quantity;
        self.balance = balance;
        self.last_at = movement.created_at;
        self.sale_id = movement.sale_id;
        keep_if_same(&mut self.note, movement.note);
        keep_if_same(&mut self.user_name, Some(movement.user_name));
    }
}

fn keep_if_same(kept: &mut Option<String>, other: Option<String>) {
    if *kept != other {
        *kept = None;
    }
}

#[derive(db::FromRow)]
struct CardMovement {
    id: u64,
    #[db(rename = "type")]
    kind: MovementKind,
    quantity: i64,
    supplier_name: Option<String>,
    note: Option<String>,
    sale_id: Option<u64>,
    stock_entry_id: Option<u64>,
    created_at: Timestamp,
    user_name: String,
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
    /// Whether its drawer came up short or over, or nobody counted it.
    pub fn is_off(&self) -> bool {
        self.is_uncounted || self.cash_difference.is_some_and(|difference| difference != 0)
    }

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
        let drawers = ShiftDrawer::of_each(&shifts).await?;
        let mut summaries = Vec::with_capacity(shifts.len());

        for shift in shifts {
            let cashier = cashiers[&shift.user_id];
            summaries.push(ShiftSummary {
                cashier: cashier.name.clone(),
                is_uncounted: shift.is_uncounted()?,
                cash_difference: drawers[&shift.id].cash_difference,
                overtime_minutes: shift.overtime_minutes()?,
                overtime_waits: shift.overtime_waits(cashier)?,
                shift,
            });
        }

        Ok(summaries)
    }
}
