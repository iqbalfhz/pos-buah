use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::models::{Product, StockPayment, Supplier, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewStockEntry {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    quantity: u32,
    #[validate(required)]
    cost: u32,
    #[validate(required.message("Pilih pemasok."), exists(Supplier::id))]
    supplier_id: u64,
    #[validate(required.message("Pilih lunas atau belum dibayar."))]
    payment: StockPayment,
}

pub async fn create() -> laravel::Result<Page> {
    let products = Product::active_options().await?;
    let suppliers = Supplier::options().await?;

    Ok(inertia::render("StockEntries/Create", props! { products, suppliers }))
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
        &supplier,
        input.payment,
    )
    .await?;

    Ok(redirect!(create).with("status", "Stok masuk dicatat."))
}
