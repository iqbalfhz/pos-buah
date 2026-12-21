use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::inertia::Inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::shifts;
use crate::http::middleware::accounts::log_out_because;
use crate::models::{Shift, User};

const SHIFT_ENDED: &str = "Shift 1 selesai jam 15.00. Kalau lembur, login lagi dan pilih Shift 2.";

/// Karyawan need an open shift to work, and Shift 1 ends with a logout at 15.00.
#[middleware]
pub async fn require_open_shift(
    auth: Auth<User>,
    inertia: Inertia,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(next.run(request).await);
    };

    match Shift::open_for(&user).await? {
        Some(shift) if shift.has_ended()? => end_shift(shift, auth, inertia).await,
        None if !user.is_pemilik() => Ok(redirect!(shifts::create).into_response()),
        _ => Ok(next.run(request).await),
    }
}

async fn end_shift(mut shift: Shift, auth: Auth<User>, inertia: Inertia) -> laravel::Result<Response> {
    actions::shifts::close(&mut shift, None).await?;

    log_out_because(SHIFT_ENDED, auth, inertia).await
}
