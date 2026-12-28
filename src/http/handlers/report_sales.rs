use laravel::http::Download;
use laravel::prelude::*;

use crate::models::{User, store_now};
use crate::reports::{PeriodFilters, ReportPolicy, Sheet, file_name};

/// Every receipt of the report pemilik is looking at, as a CSV for a spreadsheet.
pub async fn index(user: Authenticated<User>, Query(filters): Query<PeriodFilters>) -> laravel::Result<Download> {
    user.authorize(ReportPolicy::download, ()).await?;

    let days = filters.days(store_now()?.date())?;
    let sheet = Sheet::sales(days).await?;

    Ok(Download::new(
        file_name("laporan-per-transaksi", days, "csv"),
        sheet.to_csv(),
    ))
}
