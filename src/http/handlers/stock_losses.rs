pub mod cancellations;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::Cancelling;
use crate::models::{Product, StockLossPolicy, StockMovement, User, store_now};
use crate::reports::{StockLoss, StoreDays};

#[laravel::input]
#[validate(authenticated)]
pub struct NewStockLoss {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    quantity: u32,
    #[validate(required, one_of(["busuk", "rusak", "susut"]))]
    reason: String,
}

/// The form, under today's discards: everyone's for pemilik, their own for karyawan.
pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let products = Product::active_options().await?;
    let today = StoreDays::single(store_now()?.date());
    let recorded_by = (!user.is_pemilik()).then_some(&user);
    let losses = StockLoss::during(today, recorded_by).await?;

    Ok(inertia::render("StockLosses/Create", props! { products, losses }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewStockLoss>,
) -> laravel::Result<Redirect> {
    actions::stock::discard(&user, input.product_id, input.quantity, &input.reason).await?;

    Ok(redirect!(create).with("status", "Buah terbuang dicatat."))
}

/// `{stock_loss}` names a stock movement, which route model binding would look for as `{stock_movement}`.
pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let loss = StockMovement::stock_loss(id).await?;
    user.authorize(StockLossPolicy::view, &loss).await?;

    let cancelling = Cancelling::of(loss.cancelled_by, loss.cancel_reason.as_deref()).await?;
    let can_cancel = loss.cancelled_at.is_none() && user.can(StockLossPolicy::cancel, &loss).await?;

    Ok(inertia::render(
        "StockLosses/Show",
        props! {
            loss => StockLoss::of(&loss).await?,
            cancelling,
            can_cancel,
        },
    ))
}
