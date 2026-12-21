use laravel::Enum;
use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::crypt;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Shift, ShiftKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Pemilik,
    Karyawan,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    #[auth(username)]
    pub username: String,
    pub role: Role,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub pin_hash: Option<PasswordHash>,
    /// Tells the cashier PC that the PIN it knows was replaced.
    pub pin_set_at: Option<Timestamp>,
    #[default]
    pub is_active: bool,
    /// Zero until pemilik fill it in. Kept out of the pages karyawan open, like the one below.
    #[default]
    #[serde(skip)]
    pub shift_wage: u32,
    /// For each hour.
    #[default]
    #[serde(skip)]
    pub overtime_wage: u32,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_pemilik(&self) -> bool {
        self.role == Role::Pemilik
    }
}

/// Proves who made an offline sale, because someone else may be logged in by the time it's sent. The
/// browser only ever holds it encrypted.
#[derive(Serialize, Deserialize)]
pub struct OfflinePass {
    user_id: u64,
}

impl OfflinePass {
    pub fn issue(user: &User) -> laravel::Result<String> {
        crypt::encrypt(OfflinePass { user_id: user.id })
    }

    /// Whom the pass was issued to, or `None` when it isn't from this server.
    pub async fn cashier(pass: &str) -> laravel::Result<Option<User>> {
        let Ok(pass) = crypt::decrypt::<OfflinePass>(pass) else {
            return Ok(None);
        };

        User::find(pass.user_id).await
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_pemilik()
    }

    /// Pemilik edit karyawan and themselves, but never another pemilik.
    pub fn update(user: &User, account: &User) -> bool {
        user.is_pemilik() && (user.id == account.id || !account.is_pemilik())
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            username: fake.unique().user_name(),
            role: Role::Karyawan,
            password: "password",
        })
    }

    pub fn pemilik(self) -> Self {
        self.state(|user, _| user.role(Role::Pemilik))
    }

    pub fn inactive(self) -> Self {
        self.state(|user, _| user.is_active(false))
    }

    pub fn with_pin(self, pin: &'static str) -> Self {
        self.state(move |user, _| user.pin_hash(pin).pin_set_at(laravel::now()))
    }

    /// Opens a Shift 2 for the user, because it never ends on its own, whatever the time.
    pub fn on_shift(self) -> Self {
        self.after_creating(|user| async move {
            create!(Shift {
                uuid: str::uuid(),
                user_id: user.id,
                kind: ShiftKind::Shift2,
                opening_cash: 0_u32,
                opened_at: laravel::now(),
            })
            .await?;

            Ok(())
        })
    }
}
