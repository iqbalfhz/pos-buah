use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

/// A regular pemilik know well enough to let them pay later (bon).
#[model]
pub struct Customer {
    pub id: u64,
    pub name: String,
    pub phone: Option<String>,
    pub note: Option<String>,
    /// The most this customer may owe. `None` means no limit, and zero means no bon at all.
    pub debt_limit: Option<u32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_pemilik()
    }
}

#[factory(Customer)]
pub struct CustomerFactory;

impl CustomerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
        create!(Customer {
            name: fake.unique().name(),
        })
    }
}
