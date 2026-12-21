use laravel::hash::{self, Password};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;

use crate::http::handlers::sales;
use crate::models::User;

const PIN_ATTEMPTS_PER_MINUTE: u32 = 5;

#[laravel::input]
#[validate(authenticated)]
pub struct NewOfflineLogin {
    #[validate(required)]
    pin: Password,
}

/// Checks the PIN, so the cashier's PC can lock its offline login with it. The PIN's hash stays here.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewOfflineLogin>,
) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(PIN_ATTEMPTS_PER_MINUTE);
    if rate_limit::attempt(&format!("pin:{}", user.id), limit).await?.is_err() {
        invalid!(pin => "Terlalu banyak percobaan. Coba lagi satu menit lagi.");
    }

    let is_correct = match &user.pin_hash {
        Some(pin_hash) => hash::check(&input.pin, pin_hash).await,
        None => false,
    };
    if !is_correct {
        invalid!(pin => "PIN salah.");
    }

    Ok(redirect!(sales::create).with("status", "Login offline aktif di PC ini."))
}
