use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::sales;
use crate::models::{Sale, SalePolicy, User};

#[laravel::input]
#[validate(authorize(SalePolicy::void, route("sale")))]
pub struct NewVoid {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn create(user: Authenticated<User>, sale: Sale) -> laravel::Result<Response> {
    user.authorize(SalePolicy::void, &sale).await?;

    if sale.voided_at.is_some() || !sale.returns().await?.is_empty() {
        return Ok(redirect!(sales::show, &sale).into_response());
    }

    let customer = sale.customer().await?.map(|customer| customer.name);

    Ok(inertia::render("Sales/Voids/Create", props! { sale, customer }).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    sale: Sale,
    Valid(input): Valid<NewVoid>,
) -> laravel::Result<Redirect> {
    actions::sales::void(&user, &sale, &input.reason).await?;

    Ok(redirect!(sales::show, &sale).with("status", "Transaksi dibatalkan dan stoknya sudah kembali."))
}
