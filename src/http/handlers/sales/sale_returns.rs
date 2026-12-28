use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions;
use crate::actions::sale_returns::ReturnedLine;
use crate::http::handlers::{Drawer, sales};
use crate::models::{PaymentMethod, Sale, SaleItem, SalePolicy, SaleReturn, SaleReturnItem, SellBy, Settings, User};

#[laravel::input]
#[validate(authorize(SalePolicy::refund, route("sale")))]
pub struct NewSaleReturn {
    /// A sale holds at most 100 lines.
    #[validate(required.message("Isi jumlah barang yang diretur."), max_items(100))]
    items: Vec<NewSaleReturnItem>,
    /// Short enough to fit in the note of the fruit thrown away, after the receipt number.
    #[validate(required.message("Tulis alasan retur."), max_length(200))]
    reason: String,
    /// Only pemilik choose, and only for cash.
    from_drawer: Option<bool>,
}

#[laravel::input]
pub struct NewSaleReturnItem {
    #[validate(required)]
    sale_item_id: u64,
    /// Empty when this line isn't returned.
    quantity: Option<u32>,
    discarded: Option<bool>,
}

/// A line of the sale, and how much of it is still on the receipt.
#[derive(Serialize)]
struct ReturnableItem {
    #[serde(flatten)]
    item: SaleItem,
    left: u32,
}

/// A return as receipts show it.
#[derive(Serialize)]
pub(super) struct ReturnReceipt {
    #[serde(flatten)]
    sale_return: SaleReturn,
    items: Vec<ReturnedItem>,
}

/// A returned line, named and priced by its sale item, without its cost.
#[derive(Serialize)]
struct ReturnedItem {
    product_name: String,
    sell_by: SellBy,
    quantity: u32,
    subtotal: u32,
    discarded: bool,
}

pub async fn create(user: Authenticated<User>, sale: Sale) -> laravel::Result<Response> {
    user.authorize(SalePolicy::refund, &sale).await?;

    let items = sale.items().await?;
    let left = actions::sale_returns::left_of(&items).await?;
    if !is_returnable(&sale, &left) {
        return Ok(redirect!(sales::show, &sale).into_response());
    }

    let asks_drawer = user.is_pemilik() && sale.payment_method == PaymentMethod::Cash;
    let drawer = match asks_drawer {
        true => Drawer::running().await?,
        false => None,
    };
    let items: Vec<ReturnableItem> = items
        .into_iter()
        .map(|item| ReturnableItem {
            left: left[&item.id],
            item,
        })
        .collect();
    let remaining_total = remaining_total(&sale, &sale.returns().await?);
    let customer = sale.customer().await?.map(|customer| customer.name);

    Ok(inertia::render(
        "Sales/Returns/Create",
        props! { sale, items, remaining_total, customer, asks_drawer, drawer },
    )
    .into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    sale: Sale,
    Valid(input): Valid<NewSaleReturn>,
) -> laravel::Result<Redirect> {
    let lines: Vec<ReturnedLine> = input
        .items
        .iter()
        .map(|item| ReturnedLine {
            sale_item_id: item.sale_item_id,
            quantity: item.quantity.unwrap_or(0),
            discarded: item.discarded.unwrap_or(false),
        })
        .collect();

    let sale_return = actions::sale_returns::record(&user, &sale, &lines, &input.reason, input.from_drawer).await?;

    // Only a fresh return opens the print dialog; reopening its slip later doesn't.
    inertia::flash("print", true)?;

    Ok(redirect!(show, &sale_return))
}

/// The slip of one return, with what was left of the sale's total after it.
pub async fn show(user: Authenticated<User>, sale_return: SaleReturn) -> laravel::Result<Page> {
    let sale = Sale::find_or_fail(sale_return.sale_id).await?;
    user.authorize(SalePolicy::view, &sale).await?;

    let until_this: Vec<SaleReturn> = sale
        .returns()
        .await?
        .into_iter()
        .filter(|earlier| earlier.id <= sale_return.id)
        .collect();
    let remaining_total = remaining_total(&sale, &until_this);
    let items = returned_items(&sale_return).await?;
    let recorded_by = User::find_or_fail(sale_return.user_id).await?.name;
    let customer = sale.customer().await?.map(|customer| customer.name);
    let settings = Settings::current().await?;

    Ok(inertia::render(
        "Sales/Returns/Show",
        props! { sale, sale_return, items, recorded_by, remaining_total, customer, settings },
    ))
}

/// Whether `user` may still take fruit back from `sale`.
pub(super) async fn can_return(user: &User, sale: &Sale) -> laravel::Result<bool> {
    let left = actions::sale_returns::left_of(&sale.items().await?).await?;

    Ok(is_returnable(sale, &left) && user.can(SalePolicy::refund, sale).await?)
}

/// The sale's returns, oldest first, with their lines.
pub(super) async fn receipts_of(sale: &Sale) -> laravel::Result<Vec<ReturnReceipt>> {
    let mut receipts = Vec::new();

    for sale_return in sale.returns().await? {
        receipts.push(ReturnReceipt {
            items: returned_items(&sale_return).await?,
            sale_return,
        });
    }

    Ok(receipts)
}

/// Voided sales and order pickups are never returned, and a sale returned whole has nothing left.
fn is_returnable(sale: &Sale, left: &HashMap<u64, u32>) -> bool {
    sale.voided_at.is_none() && sale.order_id.is_none() && left.values().any(|&quantity| quantity > 0)
}

/// A late offline receipt may lower the total below what came back already.
fn remaining_total(sale: &Sale, returns: &[SaleReturn]) -> u32 {
    sale.total
        .saturating_sub(returns.iter().map(|sale_return| sale_return.refund).sum::<u32>())
}

async fn returned_items(sale_return: &SaleReturn) -> laravel::Result<Vec<ReturnedItem>> {
    let lines = SaleReturnItem::query()
        .filter(SaleReturnItem::sale_return_id.eq(sale_return.id))
        .order_by(SaleReturnItem::id)
        .get()
        .await?;
    let sold: HashMap<u64, SaleItem> = SaleItem::query()
        .filter(SaleItem::id.is_in(lines.iter().map(|line| line.sale_item_id)))
        .get()
        .await?
        .into_iter()
        .map(|item| (item.id, item))
        .collect();

    Ok(lines
        .into_iter()
        .map(|line| {
            let item = &sold[&line.sale_item_id];

            ReturnedItem {
                product_name: item.product_name.clone(),
                sell_by: item.sell_by,
                quantity: line.quantity,
                subtotal: line.subtotal,
                discarded: line.discarded,
            }
        })
        .collect())
}
