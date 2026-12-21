use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::inertia::Inertia;
use laravel::prelude::*;

use crate::http::handlers::sessions;
use crate::models::User;

const ACCOUNT_INACTIVE: &str = "Akun ini sudah nonaktif. Hubungi pemilik toko.";

/// Turns away deactivated accounts, both right after login and in the middle of a session.
#[middleware]
pub async fn require_active_account(
    auth: Auth<User>,
    inertia: Inertia,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if auth.user().await?.is_some_and(|user| !user.is_active) {
        return log_out_because(ACCOUNT_INACTIVE, auth, inertia).await;
    }

    Ok(next.run(request).await)
}

pub async fn log_out_because(reason: &str, auth: Auth<User>, inertia: Inertia) -> laravel::Result<Response> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(redirect!(sessions::create).with("status", reason).into_response())
}
