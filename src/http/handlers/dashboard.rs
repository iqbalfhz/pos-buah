use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;

use crate::models::{Customer, Order, Product, Sale, User, store_now};
use crate::reports::{
    BestSeller, DayEarnings, PaymentTotals, ProductStock, ShiftSummary, StoreDays, UncheckedDay, ValidSale,
    negative_stock, sales_to_review,
};

const CHART_DAYS: i64 = 7;
const BEST_SELLERS: usize = 5;
const RECENT_SALES: u64 = 5;

/// Pemilik see how the store is doing. Karyawan see their own sales today, without cost or profit.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let today = store_now()?.date();

    if user.is_pemilik() {
        store_dashboard(today).await
    } else {
        cashier_dashboard(&user, today).await
    }
}

async fn store_dashboard(today: Date) -> laravel::Result<Page> {
    let week = StoreDays {
        first: today.checked_sub((CHART_DAYS - 1).days())?,
        last: today,
    };
    let today_only = StoreDays::single(today);
    let active_products = Product::query()
        .filter(Product::is_active.eq(true))
        .order_by(Product::name)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            today,
            days => DayEarnings::every_day(week).await?,
            payments => PaymentTotals::during(today_only, None, &ValidSale::during(today_only, None).await?).await?,
            best_sellers => BestSeller::during(today_only, BEST_SELLERS).await?,
            negative_stock => negative_stock().await?,
            sales_to_review => sales_to_review().await?,
            uncounted_shifts => ShiftSummary::uncounted_during(week).await?,
            shifts_to_review => ShiftSummary::to_review().await?,
            overdue_customers => Customer::overdue(today).await?,
            running_out => ProductStock::running_out(today).await?,
            aging => ProductStock::aging(today).await?,
            orders_due => Order::due(today).await?,
            unchecked_payments => UncheckedDay::until(today).await?,
            stock => ProductStock::of(active_products, today).await?,
        },
    ))
}

async fn cashier_dashboard(cashier: &User, today: Date) -> laravel::Result<Page> {
    let today_only = StoreDays::single(today);
    let sales = ValidSale::during(today_only, Some(cashier)).await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            today,
            transactions => sales.len(),
            payments => PaymentTotals::during(today_only, Some(cashier), &sales).await?,
            recent_sales => Sale::query()
                .filter(Sale::user_id.eq(cashier.id))
                .filter(today_only.include(Sale::created_at)?)
                .latest(Sale::id)
                .limit(RECENT_SALES)
                .get()
                .await?,
        },
    ))
}
