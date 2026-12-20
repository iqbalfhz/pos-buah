use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::actions::sales::SaleLine;
use crate::http::handlers::shifts;
use crate::models::{PaymentMethod, Product, Sale, SaleItem, SalePolicy, Shift, User};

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

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if Shift::open_for(&user).await?.is_none() {
        return Ok(open_a_shift_first().into_response());
    }

    let products = Product::for_cashier().await?;

    Ok(inertia::render("Sales/Create", props! { products }).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewSale>,
) -> laravel::Result<Redirect> {
    let Some(shift) = Shift::open_for(&user).await? else {
        return Ok(open_a_shift_first());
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

    // Only a fresh sale opens the print dialog; reopening a receipt later doesn't.
    inertia::flash("print", true)?;

    Ok(redirect!(show, &sale))
}

pub async fn show(user: Authenticated<User>, sale: Sale) -> laravel::Result<Page> {
    user.authorize(SalePolicy::view, &sale).await?;

    let items = SaleItem::query()
        .filter(SaleItem::sale_id.eq(sale.id))
        .order_by(SaleItem::id)
        .get()
        .await?;
    let items_total: u64 = items.iter().map(|item| u64::from(item.subtotal)).sum();
    let cashier = User::find_or_fail(sale.user_id).await?.name;

    Ok(inertia::render(
        "Sales/Show",
        props! { sale, items, items_total, cashier },
    ))
}

fn open_a_shift_first() -> Redirect {
    redirect!(shifts::create).with("status", "Buka shift dulu sebelum berjualan.")
}
