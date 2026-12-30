use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::{Customer, Order, User, store_now};
use crate::reports::{
    CashOutEntry, CashierSales, Earnings, HourlySales, NetProfit, PaymentTotals, Period, PeriodFilters,
    ProductEarnings, ProductStock, ShiftSummary, StockNote, StoreDays, SupplierPurchases, UncheckedDay, ValidSale,
    discounts, earnings_by_day, negative_stock, sales_to_review,
};

/// Pemilik see the whole store for any day, week, month, or year. Karyawan see their own sales today.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PeriodFilters>,
) -> laravel::Result<Page> {
    let today = store_now()?.date();

    if user.is_pemilik() {
        store_report(filters.period, filters.date.unwrap_or(today), today).await
    } else {
        cashier_report(&user, today).await
    }
}

async fn store_report(period: Period, date: Date, today: Date) -> laravel::Result<Page> {
    let days = StoreDays::around(date, period)?;
    let sales = ValidSale::during(days, None).await?;
    let earnings = earnings_by_day(days, &sales).await?;
    let total = Earnings::total(&earnings);
    let previous_days = days.previous(period, today)?;
    let previous_sales = ValidSale::during(previous_days, None).await?;
    let previous_total = Earnings::total(&earnings_by_day(previous_days, &previous_sales).await?);
    let stock_notes = match period {
        Period::Hari => StockNote::during(days).await?,
        Period::Minggu | Period::Bulan | Period::Tahun => Vec::new(),
    };
    let shifts = ShiftSummary::during(days, None).await?;
    let cashiers = CashierSales::during(days, &sales, &shifts).await?;
    // A year has hundreds of shifts, so it lists only the drawers worth a look.
    let (earnings, shifts) = match period {
        Period::Tahun => (
            Earnings::by_month(&earnings),
            shifts.into_iter().filter(ShiftSummary::is_off).collect(),
        ),
        Period::Hari | Period::Minggu | Period::Bulan => (earnings, shifts),
    };

    Ok(inertia::render(
        "Reports/Store",
        props! {
            period,
            date,
            days,
            net_profit => NetProfit::during(days, &total).await?,
            total,
            previous_days,
            previous_total,
            payments => PaymentTotals::during(days, None, &sales).await?,
            discounts => discounts(days).await?,
            earnings,
            stock_notes,
            product_earnings => ProductEarnings::during(days).await?,
            hourly => HourlySales::of(&sales)?,
            cashiers,
            supplier_purchases => SupplierPurchases::during(days).await?,
            cash_outs => CashOutEntry::during(days).await?,
            negative_stock => negative_stock().await?,
            sales_to_review => sales_to_review().await?,
            shifts_to_review => ShiftSummary::to_review().await?,
            overdue_customers => Customer::overdue(today).await?,
            running_out => ProductStock::running_out(today).await?,
            aging => ProductStock::aging(today).await?,
            orders_due => Order::due(today).await?,
            unchecked_payments => UncheckedDay::until(today).await?,
            today,
            shifts,
        },
    ))
}

/// Leaves out cost and profit, which only pemilik may see.
async fn cashier_report(cashier: &User, today: Date) -> laravel::Result<Page> {
    let days = StoreDays::single(today);
    let sales = ValidSale::during(days, Some(cashier)).await?;

    Ok(inertia::render(
        "Reports/Cashier",
        props! {
            transactions => sales.len(),
            payments => PaymentTotals::during(days, Some(cashier), &sales).await?,
            shifts => ShiftSummary::during(days, Some(cashier)).await?,
        },
    ))
}
