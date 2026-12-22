use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use serde::{Deserialize, Serialize};

use crate::models::{Customer, CustomerPolicy, DebtPayment, Settings, User, longest_unpaid_first, store_now};

const RECENT_PAYMENTS: u64 = 30;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CustomerSort {
    #[default]
    Nama,
    UtangTerlama,
}

#[laravel::query]
pub struct CustomerFilters {
    #[default]
    search: String,
    #[default]
    sort: CustomerSort,
}

#[laravel::input(fills = Customer)]
#[validate(authorize(CustomerPolicy::manage))]
pub struct NewCustomer {
    #[validate(
        required,
        max_length(60),
        unique(Customer::name).message("Nama pelanggan sudah dipakai.")
    )]
    name: String,
    #[validate(max_length(30))]
    phone: Option<String>,
    #[validate(max_length(255))]
    note: Option<String>,
    debt_limit: Option<u32>,
}

#[laravel::input(fills = Customer)]
#[validate(authorize(CustomerPolicy::manage))]
pub struct EditCustomer {
    #[validate(
        required,
        max_length(60),
        unique(Customer::name, ignore = route).message("Nama pelanggan sudah dipakai.")
    )]
    name: String,
    #[validate(max_length(30))]
    phone: Option<String>,
    #[validate(max_length(255))]
    note: Option<String>,
    debt_limit: Option<u32>,
    #[serde(default)]
    is_active: bool,
}

/// Karyawan look up debts here too, but only pemilik change customers.
pub async fn index(user: Authenticated<User>, Query(filters): Query<CustomerFilters>) -> laravel::Result<Page> {
    let can_manage = user.can(CustomerPolicy::manage, ()).await?;
    let customers = Customer::query()
        .filter(Customer::name.contains(&filters.search))
        .order_by(Customer::is_active.desc())
        .order_by(Customer::name)
        .get()
        .await?
        .into_iter()
        .map(|customer| shown_to(can_manage, customer))
        .collect();
    let mut customers = Customer::with_debts(customers, store_now()?.date()).await?;
    if filters.sort == CustomerSort::UtangTerlama {
        longest_unpaid_first(&mut customers);
    }

    Ok(inertia::render(
        "Customers/Index",
        props! {
            customers,
            search => filters.search,
            sort => filters.sort,
            can_manage,
            reminder_days => Settings::current().await?.debt_reminder_days,
        },
    ))
}

/// What the customer owes, the bon behind it, and their latest payments, where the cashier records a
/// new one. Pemilik also send the customer a reminder from here.
pub async fn show(user: Authenticated<User>, customer: Customer) -> laravel::Result<Page> {
    let can_manage = user.can(CustomerPolicy::manage, ()).await?;
    let debt = customer.debt().await?;
    let unpaid_bon = customer.unpaid_bon().await?;
    let payments = DebtPayment::query()
        .filter(DebtPayment::customer_id.eq(customer.id))
        .latest(DebtPayment::id)
        .limit(RECENT_PAYMENTS)
        .get()
        .await?;

    Ok(inertia::render(
        "Customers/Show",
        props! {
            customer => shown_to(can_manage, customer),
            debt,
            unpaid_bon,
            payments,
            can_manage,
            settings => Settings::current().await?,
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(CustomerPolicy::manage, ()).await?;

    Ok(inertia::render("Customers/Create", props! {}))
}

pub async fn store(Valid(input): Valid<NewCustomer>) -> laravel::Result<Redirect> {
    create!(Customer { ..input }).await?;

    Ok(redirect!(index).with("status", "Pelanggan ditambahkan."))
}

pub async fn edit(user: Authenticated<User>, customer: Customer) -> laravel::Result<Page> {
    user.authorize(CustomerPolicy::manage, ()).await?;

    Ok(inertia::render("Customers/Edit", props! { customer }))
}

pub async fn update(mut customer: Customer, Valid(input): Valid<EditCustomer>) -> laravel::Result<Redirect> {
    update!(customer { ..input }).await?;

    Ok(redirect!(index).with("status", "Pelanggan disimpan."))
}

/// Karyawan only need who owes what, so phone numbers and notes stay with pemilik.
fn shown_to(can_manage: bool, mut customer: Customer) -> Customer {
    if !can_manage {
        customer.phone = None;
        customer.note = None;
    }

    customer
}
