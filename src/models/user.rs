use laravel::Enum;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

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
}
