use laravel::http::Download;
use laravel::prelude::*;

use crate::models::{User, store_now};
use crate::reports::{Period, PeriodFilters, ReportPolicy, Sheet, file_name, workbook};

/// The report pemilik is looking at as one Excel file: its days, its months for a year, its receipts,
/// and its suppliers, each on their own tab.
pub async fn show(user: Authenticated<User>, Query(filters): Query<PeriodFilters>) -> laravel::Result<Download> {
    user.authorize(ReportPolicy::download, ()).await?;

    let days = filters.days(store_now()?.date())?;
    let mut sheets = vec![Sheet::days(days).await?];
    if filters.period == Period::Tahun {
        sheets.push(Sheet::months(days).await?);
    }
    sheets.push(Sheet::sales(days).await?);
    sheets.push(Sheet::suppliers(days).await?);

    Ok(Download::new(file_name("laporan", days, "xlsx"), workbook(&sheets)?))
}
