use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::actions;
use crate::actions::sales::{OfflineSale, SaleLine};
use crate::models::{PaymentMethod, Product, Shift};

#[laravel::input]
#[validate(authenticated)]
pub struct NewOfflineSale {
    #[validate(required)]
    uuid: Uuid,
    #[validate(required)]
    shift_pass: String,
    #[validate(required, min_value(1))]
    sequence: u32,
    #[validate(required)]
    created_at: Timestamp,
    #[validate(required)]
    payment_method: PaymentMethod,
    #[validate(required)]
    paid_amount: u32,
    #[validate(required)]
    total: u32,
    #[validate(required)]
    items: Vec<NewOfflineSaleItem>,
}

#[laravel::input]
pub struct NewOfflineSaleItem {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required)]
    price: u32,
    #[validate(required, min_value(1))]
    quantity: u32,
}

/// Takes in one sale the cashier's browser kept while offline. The browser forgets it only after a 204.
pub async fn store(Valid(input): Valid<NewOfflineSale>) -> laravel::Result<NoContent> {
    let Some(shift) = Shift::from_pass(&input.shift_pass).await? else {
        invalid!(shift_pass => "Shift transaksi ini tidak dikenali.");
    };
    let (lines, prices) = input
        .items
        .iter()
        .map(|item| {
            let line = SaleLine {
                product_id: item.product_id,
                quantity: item.quantity,
            };

            (line, item.price)
        })
        .unzip();

    let sale = OfflineSale {
        uuid: input.uuid,
        sequence: input.sequence,
        sold_at: input.created_at,
        payment_method: input.payment_method,
        paid_amount: input.paid_amount,
        total: input.total,
        lines,
        prices,
    };
    actions::sales::record_offline(&shift, &sale).await?;

    Ok(NoContent)
}
