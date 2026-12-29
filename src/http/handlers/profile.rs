use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::confirm_current_password;
use crate::models::{ChangeLog, User};

/// A blank password or PIN keeps the old one. Username and role stay with pemilik, on the Karyawan page.
#[laravel::input]
#[validate(authenticated)]
pub struct EditProfile {
    #[validate(required, max_length(255))]
    name: String,
    /// Needed only for a new password or PIN.
    current_password: Option<Password>,
    #[validate(password, confirmed)]
    password: Option<Password>,
    #[validate(digits(6).message("PIN harus 6 angka."), confirmed)]
    pin: Option<Password>,
}

/// The account itself comes with every page, as the shared `user`.
pub async fn edit() -> Page {
    inertia::render("Profile/Edit", props! {})
}

pub async fn update(
    auth: Auth<User>,
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<EditProfile>,
) -> laravel::Result<Redirect> {
    let before = user.clone();
    if input.password.is_some() || input.pin.is_some() {
        confirm_current_password(&auth, &user, input.current_password.as_ref()).await?;
    }
    // Keeps this device logged in and ends the account's other sessions.
    if let Some(password) = &input.password {
        auth.update_password(password).await?;
    }

    let mut update = user.update().name(input.name);
    if let Some(pin) = &input.pin {
        update = update.pin_hash(pin).pin_set_at(laravel::now());
    }
    update.await?;
    user.refresh().await?;
    ChangeLog::account(&user, &before, &user).await?;

    let status = match input.pin {
        Some(_) => "Profil disimpan. Ketik PIN baru sekali lagi di halaman Kasir supaya login offline tetap aktif.",
        None => "Profil disimpan.",
    };

    Ok(redirect!(edit).with("status", status))
}
