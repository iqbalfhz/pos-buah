use laravel::prelude::*;

use crate::actions;
use crate::actions::sales::SaleLine;
use crate::http::handlers::{dashboard, shifts};
use crate::models::{PaymentMethod, Product, Shift, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewSale {
    #[validate(required)]
    payment_method: PaymentMethod,
    paid_amount: Option<u32>,
    #[validate(required)]
    items: Vec<NewSaleItem>,
}

#[laravel::input]
pub struct NewSaleItem {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    quantity: u32,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewSale>,
) -> laravel::Result<Redirect> {
    let Some(shift) = Shift::open_for(&user).await? else {
        return Ok(redirect!(shifts::create).with("status", "Buka shift dulu sebelum berjualan."));
    };

    let lines: Vec<SaleLine> = input
        .items
        .iter()
        .map(|item| SaleLine {
            product_id: item.product_id,
            quantity: item.quantity,
        })
        .collect();

    let sale = actions::sales::record(&user, &shift, &lines, input.payment_method, input.paid_amount).await?;

    // Step 7 shows the receipt here instead.
    Ok(redirect!(dashboard::show).with("status", format!("Transaksi {} disimpan.", sale.number)))
}
