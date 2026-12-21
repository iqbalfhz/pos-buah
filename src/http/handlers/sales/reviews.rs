use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::sales;
use crate::models::{Sale, SalePolicy, User};

/// Pemilik looked at a flagged offline sale, so it leaves the report's warnings.
pub async fn store(user: Authenticated<User>, mut sale: Sale) -> laravel::Result<Redirect> {
    user.authorize(SalePolicy::review, ()).await?;

    update!(sale { needs_review: false }).await?;

    Ok(redirect!(sales::show, &sale).with("status", "Transaksi ini sudah dicek."))
}
