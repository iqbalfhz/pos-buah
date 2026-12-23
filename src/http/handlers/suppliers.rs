use std::cmp::Reverse;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Shift, Supplier, SupplierPayment, SupplierPolicy, User, store_now};

const RECENT_PAYMENTS: u64 = 30;

#[laravel::input(fills = Supplier)]
#[validate(authorize(SupplierPolicy::manage))]
pub struct NewSupplier {
    #[validate(
        required,
        max_length(255),
        unique(Supplier::name).message("Nama pemasok sudah dipakai.")
    )]
    name: String,
    #[validate(max_length(30))]
    phone: Option<String>,
    #[validate(max_length(255))]
    note: Option<String>,
}

#[laravel::input(fills = Supplier)]
#[validate(authorize(SupplierPolicy::manage))]
pub struct EditSupplier {
    #[validate(
        required,
        max_length(255),
        unique(Supplier::name, ignore = route).message("Nama pemasok sudah dipakai.")
    )]
    name: String,
    #[validate(max_length(30))]
    phone: Option<String>,
    #[validate(max_length(255))]
    note: Option<String>,
    #[serde(default)]
    is_active: bool,
}

/// The drawer pemilik may pay a supplier from: the running shift's, whoever runs it.
#[derive(Serialize)]
struct Drawer {
    cashier: String,
    expected_cash: i64,
}

impl Drawer {
    async fn running() -> laravel::Result<Option<Drawer>> {
        let Some(shift) = Shift::running().await? else {
            return Ok(None);
        };

        Ok(Some(Drawer {
            cashier: User::find_or_fail(shift.user_id).await?.name,
            expected_cash: shift.expected_cash().await?,
        }))
    }
}

/// Suppliers the store has owed longest come first.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SupplierPolicy::manage, ()).await?;

    let suppliers = Supplier::query()
        .order_by(Supplier::is_active.desc())
        .order_by(Supplier::name)
        .get()
        .await?;
    let mut suppliers = Supplier::with_debts(suppliers, store_now()?.date()).await?;
    suppliers.sort_by_key(|supplier| Reverse(supplier.debt_days));

    Ok(inertia::render("Suppliers/Index", props! { suppliers }))
}

/// What the store owes the supplier, the stock behind it, and the latest payments, where pemilik
/// record a new one.
pub async fn show(user: Authenticated<User>, supplier: Supplier) -> laravel::Result<Page> {
    user.authorize(SupplierPolicy::manage, ()).await?;

    let debt = supplier.debt().await?;
    let unpaid_stock_in = supplier.unpaid_stock_in().await?;
    let payments = SupplierPayment::query()
        .filter(SupplierPayment::supplier_id.eq(supplier.id))
        .latest(SupplierPayment::id)
        .limit(RECENT_PAYMENTS)
        .get()
        .await?;

    Ok(inertia::render(
        "Suppliers/Show",
        props! {
            supplier,
            debt,
            unpaid_stock_in,
            payments,
            drawer => Drawer::running().await?,
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SupplierPolicy::manage, ()).await?;

    Ok(inertia::render("Suppliers/Create", props! {}))
}

pub async fn store(Valid(input): Valid<NewSupplier>) -> laravel::Result<Redirect> {
    create!(Supplier { ..input }).await?;

    Ok(redirect!(index).with("status", "Pemasok ditambahkan."))
}

pub async fn edit(user: Authenticated<User>, supplier: Supplier) -> laravel::Result<Page> {
    user.authorize(SupplierPolicy::manage, ()).await?;

    Ok(inertia::render("Suppliers/Edit", props! { supplier }))
}

pub async fn update(mut supplier: Supplier, Valid(input): Valid<EditSupplier>) -> laravel::Result<Redirect> {
    update!(supplier { ..input }).await?;

    Ok(redirect!(index).with("status", "Pemasok disimpan."))
}
