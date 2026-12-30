pub mod cancellations;
pub mod pickups;

use std::collections::HashMap;

use laravel::Enum;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::actions;
use crate::actions::orders::Delivery;
use crate::actions::sales::SaleLine;
use crate::http::handlers::{Cancelling, Drawer};
use crate::models::{Order, OrderPolicy, PaymentMethod, Product, Sale, SalePolicy, Settings, Shift, User, store_now};

/// Picked up and cancelled orders pile up, so only the newest are listed.
const CLOSED_LIMIT: u64 = 50;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    #[default]
    Menunggu,
    Diambil,
    Dibatalkan,
}

#[laravel::query]
pub struct OrderFilters {
    #[default]
    status: OrderStatus,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewOrder {
    #[validate(required.message("Tulis nama pemesan."), max_length(100))]
    customer_name: String,
    #[validate(
        required_if(delivery, true).message("Tulis nomor WhatsApp pemesan, supaya kurir bisa menghubungi."),
        max_length(30)
    )]
    phone: Option<String>,
    #[validate(required.message("Pilih tanggal ambil."))]
    pickup_on: Date,
    #[validate(max_length(255))]
    note: Option<String>,
    /// Brought by the store's courier. What's typed for the courier is dropped otherwise.
    delivery: Option<bool>,
    #[validate(required_if(delivery, true).message("Tulis alamat antar."), max_length(255))]
    delivery_address: Option<String>,
    #[validate(max_length(50))]
    delivery_time: Option<String>,
    /// More than any courier asks around town, so a typo can't price an order out of reach.
    #[validate(max_value(1_000_000).message("Ongkir paling banyak Rp1.000.000."))]
    shipping_fee: Option<u32>,
    /// Each line costs a few queries, so a made-up list of thousands can't hold up the store.
    #[validate(
        required.message("Pilih minimal satu produk."),
        max_items(100).message("Satu pesanan paling banyak 100 baris.")
    )]
    items: Vec<NewOrderItem>,
    deposit: Option<u32>,
    #[validate(
        one_of([PaymentMethod::Cash, PaymentMethod::Qris, PaymentMethod::Transfer])
            .message("Pilih tunai, QRIS, atau transfer.")
    )]
    deposit_method: Option<PaymentMethod>,
}

#[laravel::input]
pub struct NewOrderItem {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    quantity: u32,
    discount: Option<u32>,
}

/// An order in the list, with when it was picked up. Not the sale itself, which karyawan see only
/// when it is their own.
#[derive(Serialize)]
struct ListedOrder {
    #[serde(flatten)]
    order: Order,
    picked_up_at: Option<Timestamp>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OrderFilters>,
) -> laravel::Result<Page> {
    let orders = match filters.status {
        OrderStatus::Menunggu => waiting().await?,
        OrderStatus::Diambil => picked_up().await?,
        OrderStatus::Dibatalkan => cancelled().await?,
    };
    let orders: Vec<ListedOrder> = orders
        .into_iter()
        .map(|listed| ListedOrder {
            order: listed.order.shown_to(&user),
            ..listed
        })
        .collect();

    Ok(inertia::render(
        "Orders/Index",
        props! { showing => filters.status, orders, today => store_now()?.date() },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Orders/Create",
        props! {
            // Picked up on a later day, after today's obral is over.
            products => Product::for_cashier(&HashMap::new()).await?,
            settings => Settings::current().await?,
            today => store_now()?.date(),
            has_shift => Shift::open_for(&user).await?.is_some(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewOrder>,
) -> laravel::Result<Redirect> {
    let shift = Shift::open_for(&user).await?;
    let new_order = actions::orders::NewOrder {
        customer_name: input.customer_name,
        phone: input.phone,
        pickup_on: input.pickup_on,
        note: input.note,
        lines: input
            .items
            .into_iter()
            .map(|item| SaleLine {
                product_id: item.product_id,
                quantity: item.quantity,
                discount: item.discount.unwrap_or(0),
            })
            .collect(),
        deposit: input.deposit.unwrap_or(0),
        deposit_method: input.deposit_method,
        delivery: input.delivery.unwrap_or(false).then(|| Delivery {
            address: input.delivery_address.unwrap_or_default(),
            time: input.delivery_time,
            shipping_fee: input.shipping_fee.unwrap_or(0),
        }),
    };

    let order = actions::orders::record(&user, shift.as_ref(), &new_order).await?;

    // Only a fresh order opens the print dialog; reopening it later doesn't.
    inertia::flash("print", true)?;

    Ok(redirect!(show, &order))
}

/// Every cashier may serve whoever comes to pick an order up, so every cashier sees every order.
pub async fn show(Authenticated(user): Authenticated<User>, order: Order) -> laravel::Result<Page> {
    let items = order.items().await?;
    let pickup = order.pickup().await?;
    let taken_by = User::find_or_fail(order.user_id).await?.name;
    let cancelling = Cancelling::of(order.cancelled_by, order.cancel_reason.as_deref()).await?;
    let is_waiting = order.cancelled_at.is_none() && pickup.is_none();
    let can_cancel = is_waiting && user.can(OrderPolicy::cancel, ()).await?;
    let pickup = pickup_shown_to(&user, pickup).await?;
    // How much the drawer holds is for pemilik only, and only matters to pay a deposit back.
    let drawer = if can_cancel { Drawer::running().await? } else { None };

    Ok(inertia::render(
        "Orders/Show",
        props! {
            order => order.shown_to(&user),
            items,
            pickup,
            taken_by,
            cancelling,
            is_waiting,
            can_cancel,
            drawer,
            settings => Settings::current().await?,
        },
    ))
}

async fn waiting() -> laravel::Result<Vec<ListedOrder>> {
    let orders = Order::waiting().await?;

    Ok(orders
        .into_iter()
        .map(|order| ListedOrder {
            order,
            picked_up_at: None,
        })
        .collect())
}

/// The latest picked up first.
async fn picked_up() -> laravel::Result<Vec<ListedOrder>> {
    let sales = Sale::query()
        .filter(Sale::order_id.is_not_null())
        .filter(Sale::voided_at.is_null())
        .latest(Sale::id)
        .limit(CLOSED_LIMIT)
        .get()
        .await?;
    let orders = Order::query()
        .filter(Order::id.is_in(sales.iter().filter_map(|sale| sale.order_id)))
        .get()
        .await?;
    let mut by_id: HashMap<u64, Order> = orders.into_iter().map(|order| (order.id, order)).collect();

    Ok(sales
        .into_iter()
        .filter_map(|sale| {
            let order = by_id.remove(&sale.order_id?)?;

            Some(ListedOrder {
                order,
                picked_up_at: Some(sale.created_at),
            })
        })
        .collect())
}

/// The latest cancelled first. A cancelled order was never picked up.
async fn cancelled() -> laravel::Result<Vec<ListedOrder>> {
    let orders = Order::query()
        .filter(Order::cancelled_at.is_not_null())
        .order_by(Order::cancelled_at.desc())
        .limit(CLOSED_LIMIT)
        .get()
        .await?;

    Ok(orders
        .into_iter()
        .map(|order| ListedOrder {
            order,
            picked_up_at: None,
        })
        .collect())
}

/// Karyawan open only their own sales, as in Riwayat.
async fn pickup_shown_to(user: &User, pickup: Option<Sale>) -> laravel::Result<Option<Sale>> {
    let Some(sale) = pickup else {
        return Ok(None);
    };

    Ok(user.can(SalePolicy::view, &sale).await?.then_some(sale))
}
