pub mod advances;
pub mod payrolls;

use laravel::auth::Auth;
use laravel::hash::{self, Password};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::confirm_current_password;
use crate::models::{ChangeLog, ChangeSubject, Role, User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::manage))]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required,
        max_length(255),
        regex(r"\A\S+\z").message("Username tidak boleh berisi spasi."),
        unique(User::username).message("Username sudah dipakai.")
    )]
    username: String,
    #[validate(required, password)]
    password: Password,
    #[validate(digits(6).message("PIN harus 6 angka."))]
    pin: Option<Password>,
    shift_wage: Option<u32>,
    overtime_wage: Option<u32>,
}

/// A blank password, PIN, or wage keeps the old one.
#[laravel::input]
#[validate(authorize(UserPolicy::update, route))]
pub struct EditUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required,
        max_length(255),
        regex(r"\A\S+\z").message("Username tidak boleh berisi spasi."),
        unique(User::username, ignore = route).message("Username sudah dipakai.")
    )]
    username: String,
    #[validate(password)]
    password: Option<Password>,
    /// Pemilik confirm this before changing their own password or PIN.
    current_password: Option<Password>,
    #[validate(digits(6).message("PIN harus 6 angka."))]
    pin: Option<Password>,
    shift_wage: Option<u32>,
    overtime_wage: Option<u32>,
    #[serde(default)]
    is_active: bool,
}

#[derive(Serialize)]
struct Account {
    #[serde(flatten)]
    user: User,
    has_pin: bool,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::manage, ()).await?;

    let accounts: Vec<Account> = User::query()
        .filter(User::role.eq(Role::Karyawan) | User::id.eq(user.id))
        .order_by(User::is_active.desc())
        .order_by(User::name)
        .get()
        .await?
        .into_iter()
        .map(|user| Account {
            has_pin: user.pin_hash.is_some(),
            user,
        })
        .collect();

    Ok(inertia::render("Users/Index", props! { accounts }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::manage, ()).await?;

    Ok(inertia::render("Users/Create", props! {}))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewUser>,
) -> laravel::Result<Redirect> {
    let pin_hash = match &input.pin {
        Some(pin) => Some(hash::make(pin).await?),
        None => None,
    };
    let account = create!(User {
        name: input.name,
        username: input.username,
        role: Role::Karyawan,
        password: input.password,
        pin_set_at: pin_hash.as_ref().map(|_| laravel::now().timestamp()),
        pin_hash,
        shift_wage: input.shift_wage.unwrap_or(0),
        overtime_wage: input.overtime_wage.unwrap_or(0),
    })
    .await?;
    ChangeLog::added(&user, ChangeSubject::Akun, account.id, &account.name).await?;

    Ok(redirect!(index).with("status", "Akun karyawan dibuat."))
}

pub async fn edit(user: Authenticated<User>, account: User) -> laravel::Result<Page> {
    user.authorize(UserPolicy::update, &account).await?;

    Ok(inertia::render(
        "Users/Edit",
        props! {
            is_own => account.id == user.id,
            shift_wage => account.shift_wage,
            overtime_wage => account.overtime_wage,
            account,
        },
    ))
}

pub async fn update(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    mut account: User,
    Valid(input): Valid<EditUser>,
) -> laravel::Result<Redirect> {
    let before = account.clone();
    let is_own = account.id == user.id;
    // A karyawan's forgotten password or PIN is pemilik's to reset. Their own needs the current one, as on the profile.
    if is_own && (input.password.is_some() || input.pin.is_some()) {
        confirm_current_password(&auth, &user, input.current_password.as_ref()).await?;
    }
    // Keeps this device logged in, while any other change of password ends the account's sessions.
    if is_own && let Some(password) = &input.password {
        auth.update_password(password).await?;
    }

    let mut update = account
        .update()
        .name(input.name)
        .username(input.username)
        // Pemilik can't lock themselves out.
        .is_active(input.is_active || is_own);
    if !is_own && let Some(password) = &input.password {
        update = update.password(password);
    }
    if let Some(pin) = &input.pin {
        update = update.pin_hash(pin).pin_set_at(laravel::now());
    }
    if let Some(shift_wage) = input.shift_wage {
        update = update.shift_wage(shift_wage);
    }
    if let Some(overtime_wage) = input.overtime_wage {
        update = update.overtime_wage(overtime_wage);
    }
    update.await?;
    account.refresh().await?;
    ChangeLog::account(&user, &before, &account).await?;

    Ok(redirect!(index).with("status", "Akun disimpan."))
}
