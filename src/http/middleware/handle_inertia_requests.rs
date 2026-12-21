use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Settings, Shift, ShiftKind, User};

pub struct HandleInertiaRequests;

/// The logged-in user's open shift, with the moment Shift 1 ends so the page can warn the cashier. The
/// cashier PC keeps it to go on without internet.
#[derive(Serialize)]
struct CurrentShift {
    id: u64,
    uuid: Uuid,
    kind: ShiftKind,
    opening_cash: u32,
    opened_at: Timestamp,
    ends_at: Option<Timestamp>,
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let shift = match &user {
            Some(user) => current_shift(user).await?,
            None => None,
        };

        Ok(props! {
            name => Settings::current().await?.business_name,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            user,
            shift,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}

async fn current_shift(user: &User) -> laravel::Result<Option<CurrentShift>> {
    let Some(shift) = Shift::open_for(user).await? else {
        return Ok(None);
    };

    Ok(Some(CurrentShift {
        id: shift.id,
        uuid: shift.uuid,
        kind: shift.kind,
        opening_cash: shift.opening_cash,
        opened_at: shift.opened_at,
        ends_at: shift.ends_at()?,
    }))
}
