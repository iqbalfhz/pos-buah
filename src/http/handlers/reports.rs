use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::{Product, Sale, User, store_now};
use crate::reports::{
    Earnings, PaymentTotals, Period, ShiftSummary, StockNote, StoreDays, ValidSale, discounts, earnings_by_day,
};

#[laravel::query]
pub struct ReportFilters {
    #[default]
    period: Period,
    date: Option<Date>,
}

/// Pemilik see the whole store for any day, week, or month. Karyawan see their own sales today.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Page> {
    let today = store_now()?.date();

    if user.is_pemilik() {
        store_report(filters.period, filters.date.unwrap_or(today)).await
    } else {
        cashier_report(&user, today).await
    }
}

async fn store_report(period: Period, date: Date) -> laravel::Result<Page> {
    let days = StoreDays::around(date, period)?;
    let sales = ValidSale::during(days, None).await?;
    let earnings = earnings_by_day(days, &sales).await?;
    let stock_notes = match period {
        Period::Hari => StockNote::during(days).await?,
        Period::Minggu | Period::Bulan => Vec::new(),
    };
    let negative_stock = Product::query()
        .filter(Product::stock.lt(0))
        .order_by(Product::name)
        .get()
        .await?;
    let sales_to_review = Sale::query()
        .filter(Sale::needs_review.eq(true))
        .filter(Sale::voided_at.is_null())
        .order_by(Sale::id)
        .get()
        .await?;

    Ok(inertia::render(
        "Reports/Store",
        props! {
            period,
            date,
            days,
            total => Earnings::total(&earnings),
            payments => PaymentTotals::of(&sales),
            discounts => discounts(days).await?,
            earnings,
            stock_notes,
            negative_stock,
            sales_to_review,
            shifts => ShiftSummary::during(days, None).await?,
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
            payments => PaymentTotals::of(&sales),
            shifts => ShiftSummary::during(days, Some(cashier)).await?,
        },
    ))
}
