use laravel::inertia;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::sales;
use crate::models::{Order, PaymentMethod, Shift, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewPickup {
    /// Empty when the deposit paid it all.
    #[validate(
        one_of([PaymentMethod::Cash, PaymentMethod::Qris, PaymentMethod::Transfer])
            .message("Pilih tunai, QRIS, atau transfer.")
    )]
    payment_method: Option<PaymentMethod>,
    paid_amount: Option<u32>,
}

/// Sells the order to whoever picks it up, and opens its receipt to print.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    order: Order,
    Valid(input): Valid<NewPickup>,
) -> laravel::Result<Redirect> {
    let shift = Shift::open_for(&user).await?;

    let sale = actions::orders::pick_up(&user, shift.as_ref(), &order, input.payment_method, input.paid_amount).await?;

    inertia::flash("print", true)?;

    Ok(redirect!(sales::show, &sale))
}
