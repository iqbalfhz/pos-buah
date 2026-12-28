use laravel::http::Download;
use laravel::prelude::*;

use crate::models::{User, store_now};
use crate::reports::{PeriodFilters, ReportPolicy, Sheet, file_name, workbook};

/// The report pemilik is looking at as one Excel file, its days and its receipts on their own tabs.
pub async fn show(user: Authenticated<User>, Query(filters): Query<PeriodFilters>) -> laravel::Result<Download> {
    user.authorize(ReportPolicy::download, ()).await?;

    let days = filters.days(store_now()?.date())?;
    let sheets = [Sheet::days(days).await?, Sheet::sales(days).await?];

    Ok(Download::new(file_name("laporan", days, "xlsx"), workbook(&sheets)?))
}
