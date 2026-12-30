pub mod cancellations;
pub mod supplier_returns;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::{Cancelling, Drawer};
use crate::models::{
    Product, StockEntryPolicy, StockMovement, StockPayment, Supplier, SupplierPolicy, User, store_now,
};
use crate::reports::{StockEntry, StoreDays, SupplierReturn};

#[laravel::input]
#[validate(authenticated)]
pub struct NewStockEntry {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    quantity: u32,
    #[validate(required)]
    cost: u32,
    /// Ongkos angkut, empty when there was none.
    transport_cost: Option<u32>,
    #[validate(required.message("Pilih pemasok."), exists(Supplier::id))]
    supplier_id: u64,
    #[validate(required.message("Pilih lunas atau belum dibayar."))]
    payment: StockPayment,
}

/// The form, under today's stock entries: everyone's for pemilik, their own for karyawan.
pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let products = Product::active_options().await?;
    let suppliers = Supplier::options().await?;
    let today = StoreDays::single(store_now()?.date());
    let recorded_by = (!user.is_pemilik()).then_some(&user);
    let entries = StockEntry::during(today, recorded_by).await?;

    Ok(inertia::render(
        "StockEntries/Create",
        props! { products, suppliers, entries },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewStockEntry>,
) -> laravel::Result<Redirect> {
    let supplier = Supplier::find_or_fail(input.supplier_id).await?;

    actions::stock::receive(
        &user,
        input.product_id,
        input.quantity,
        input.cost,
        input.transport_cost.unwrap_or(0),
        &supplier,
        input.payment,
    )
    .await?;

    Ok(redirect!(create).with("status", "Stok masuk dicatat."))
}

/// `{stock_entry}` names a stock movement, which route model binding would look for as `{stock_movement}`.
pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let entry = StockMovement::stock_entry(id).await?;
    user.authorize(StockEntryPolicy::view, &entry).await?;

    let cancelling = Cancelling::of(entry.cancelled_by, entry.cancel_reason.as_deref()).await?;
    let can_cancel = entry.cancelled_at.is_none() && user.can(StockEntryPolicy::cancel, &entry).await?;
    let returned = entry.returned().await?;
    let can_return = entry.cancelled_at.is_none()
        && returned.quantity < entry.quantity
        && user.can(SupplierPolicy::manage, ()).await?;
    // Paid stock comes back as money, which pemilik may put into the drawer.
    let drawer = match can_return && !entry.on_credit {
        true => Drawer::running().await?,
        false => None,
    };

    Ok(inertia::render(
        "StockEntries/Show",
        props! {
            entry => StockEntry::of(&entry).await?,
            cancelling,
            can_cancel,
            returns => SupplierReturn::of(&entry).await?,
            returned,
            can_return,
            drawer,
        },
    ))
}
