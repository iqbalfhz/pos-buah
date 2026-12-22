use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use serde::Serialize;

use crate::http::handlers::{TOO_MANY_ATTEMPTS, dashboard};
use crate::models::{Settings, User};

const LOGIN_ATTEMPTS_PER_MINUTE: u32 = 5;
const WRONG_LOGIN: &str = "Username atau password salah.";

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

/// Does what `auth.attempt(..).throttle(..)` does, with the messages in Indonesian.
pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    // Counted before the password check, so guesses sent at once can't slip past the limit.
    let key = format!(
        "login:{}|{}",
        login.username.trim().ascii().to_lowercase(),
        login.request().ip()
    );
    if rate_limit::attempt(&key, Limit::per_minute(LOGIN_ATTEMPTS_PER_MINUTE))
        .await?
        .is_err()
    {
        invalid!(username => TOO_MANY_ATTEMPTS);
    }

    let Some(user) = auth.validate(&login.username, &login.password).await? else {
        invalid!(username => WRONG_LOGIN);
    };
    auth.login(&user).await?;
    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(create))
}
