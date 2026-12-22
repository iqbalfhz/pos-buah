use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use serde::Serialize;

use crate::http::handlers::dashboard;
use crate::models::{Settings, User};

const LOGIN_ATTEMPTS_PER_MINUTE: u32 = 5;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required)]
    username: String,
    #[validate(required)]
    password: Password,
}

/// Where to find the store, the only settings a guest sees.
#[derive(Serialize)]
struct StoreContact {
    address: Option<String>,
    phone: Option<String>,
}

#[laravel::auth::page(login)]
pub async fn create() -> laravel::Result<Page> {
    let Settings { address, phone, .. } = Settings::current().await?;

    Ok(inertia::render(
        "auth/Login",
        props! { store => StoreContact { address, phone } },
    ))
}

pub async fn store(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.username, &form.password)
        .throttle(Limit::per_minute(LOGIN_ATTEMPTS_PER_MINUTE))
        .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(create))
}
