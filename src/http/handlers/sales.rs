pub mod reviews;
pub mod sale_returns;
pub mod voids;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions;
use crate::actions::sales::{Payment, SaleLine};
use crate::http::handlers::shifts;
use crate::models::{
    Customer, Markdown, MovementKind, OfflinePass, PaymentMethod, Product, Sale, SalePolicy, Settings, Shift,
    StockMovement, User, store_now,
};
use crate::reports::StoreDays;

/// A short search like "26" matches almost every receipt, so only the newest are listed.
const SEARCH_LIMIT: u64 = 50;

#[laravel::query]
pub struct SaleFilters {
    date: Option<Date>,
    /// Part of a receipt number or of a bon customer's name, looked up on every day.
    search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewSale {
    #[validate(required)]
    uuid: Uuid,
    #[validate(required)]
    payment_method: PaymentMethod,
    paid_amount: Option<u32>,
    #[validate(
        min_value(1).message("Isi uang cash yang diterima."),
        prohibited_unless(payment_method, ["qris", "transfer"]).message("Bayar campuran hanya cash dengan QRIS atau transfer.")
    )]
    cash_part: Option<u32>,
    #[validate(
        required_if(payment_method, "bon").message("Pilih pelanggan untuk bon."),
        prohibited_unless(payment_method, "bon"),
        exists(Customer::id)
    )]
    customer_id: Option<u64>,
    /// Potongan per struk, in rupiah.
    cart_discount: Option<u32>,
    /// Each line costs a few queries, so a made-up list of thousands can't hold up the store.
    #[validate(required, max_items(100).message("Satu transaksi paling banyak 100 baris."))]
    items: Vec<NewSaleItem>,
}

#[laravel::input]
pub struct NewSaleItem {
    #[validate(required, exists(Product::id))]
    product_id: u64,
    #[validate(required, min_value(1))]
    quantity: u32,
    discount: Option<u32>,
}

/// A sale in the history, with the name of who owes it when it is a bon.
#[derive(Serialize)]
struct ListedSale {
    #[serde(flatten)]
    sale: Sale,
    customer: Option<String>,
}

/// Who voided a sale and why, as recorded with the stock it returned.
#[derive(Serialize)]
struct Voiding {
    by: String,
    reason: Option<String>,
}

/// What a bon receipt prints about the customer.
#[derive(Serialize)]
struct BonReceipt {
    customer: String,
    debt: u32,
}

/// An account that may log in with a PIN on a PC that knows it.
#[derive(Serialize)]
struct OfflineAccount {
    id: u64,
    pin_set_at: Option<Timestamp>,
}

/// Pemilik browse sales by store day or search them. Karyawan see the sales of their open shift.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<SaleFilters>,
) -> laravel::Result<Page> {
    if !user.is_pemilik() {
        let sales = with_customers(sales_in_open_shift(&user).await?).await?;

        return Ok(inertia::render(
            "Sales/Index",
            props! { sales, date => None::<Date>, search => None::<String>, search_limit => SEARCH_LIMIT },
        ));
    }

    let date = match filters.date {
        Some(date) => date,
        None => store_now()?.date(),
    };
    let sales = match &filters.search {
        Some(search) => sales_matching(search).await?,
        None => sales_on(date).await?,
    };
    let sales = with_customers(sales).await?;

    Ok(inertia::render(
        "Sales/Index",
        props! { sales, date, search => filters.search, search_limit => SEARCH_LIMIT },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if Shift::open_for(&user).await?.is_none() {
        return Ok(open_a_shift_first().into_response());
    }

    Ok(inertia::render(
        "Sales/Create",
        props! {
            products => Product::for_cashier(&Markdown::prices().await?).await?,
            settings => Settings::current().await?,
            offline_pass => OfflinePass::issue(&user)?,
            offline_accounts => offline_accounts().await?,
            last_receipt => actions::sales::last_receipt(&store_now()?).await?,
            customers => Customer::for_bon().await?,
        },
    )
    .into_response())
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
            discount: item.discount.unwrap_or(0),
        })
        .collect();

    let sale = actions::sales::record(
        &user,
        &shift,
        input.uuid,
        &lines,
        input.cart_discount.unwrap_or(0),
        &Payment {
            method: input.payment_method,
            paid_amount: input.paid_amount,
            cash_part: input.cash_part,
            customer_id: input.customer_id,
        },
    )
    .await?;

    // Only a fresh sale opens the print dialog; reopening a receipt later doesn't.
    inertia::flash("print", true)?;

    Ok(redirect!(show, &sale))
}

pub async fn show(user: Authenticated<User>, sale: Sale) -> laravel::Result<Page> {
    user.authorize(SalePolicy::view, &sale).await?;

    let items = sale.items().await?;
    let items_total: u64 = items.iter().map(|item| u64::from(item.subtotal)).sum();
    let cashier = User::find_or_fail(sale.user_id).await?.name;
    let voiding = voiding_of(&sale).await?;
    let returns = sale_returns::receipts_of(&sale).await?;
    let can_void = sale.voided_at.is_none() && returns.is_empty() && user.can(SalePolicy::void, &sale).await?;
    let can_return = sale_returns::can_return(&user, &sale).await?;
    let can_review = sale.needs_review && user.can(SalePolicy::review, ()).await?;
    let settings = Settings::current().await?;
    let bon = bon_of(&sale).await?;

    Ok(inertia::render(
        "Sales/Show",
        props! { sale, items, items_total, cashier, voiding, returns, can_void, can_return, can_review, settings, bon },
    ))
}

async fn bon_of(sale: &Sale) -> laravel::Result<Option<BonReceipt>> {
    let (Some(customer), Some(debt)) = (sale.customer().await?, sale.customer_debt) else {
        return Ok(None);
    };

    Ok(Some(BonReceipt {
        customer: customer.name,
        debt,
    }))
}

/// The PC forgets every offline login that isn't here, or whose PIN was replaced since.
async fn offline_accounts() -> laravel::Result<Vec<OfflineAccount>> {
    let users = User::query()
        .filter(User::is_active.eq(true))
        .filter(User::pin_hash.is_not_null())
        .get()
        .await?;

    Ok(users
        .into_iter()
        .map(|user| OfflineAccount {
            id: user.id,
            pin_set_at: user.pin_set_at,
        })
        .collect())
}

async fn sales_in_open_shift(user: &User) -> laravel::Result<Vec<Sale>> {
    let Some(shift) = Shift::open_for(user).await? else {
        return Ok(Vec::new());
    };

    Sale::query()
        .filter(Sale::shift_id.eq(shift.id))
        .latest(Sale::id)
        .get()
        .await
}

async fn sales_on(date: Date) -> laravel::Result<Vec<Sale>> {
    Sale::query()
        .filter(StoreDays::single(date).include(Sale::created_at)?)
        .latest(Sale::id)
        .get()
        .await
}

/// Newest first, on every day.
async fn sales_matching(search: &str) -> laravel::Result<Vec<Sale>> {
    let customers = Customer::query()
        .filter(Customer::name.contains(search))
        .select_column(Customer::id);

    Sale::query()
        .filter(Sale::number.contains(search) | Sale::customer_id.is_in(customers))
        .latest(Sale::id)
        .limit(SEARCH_LIMIT)
        .get()
        .await
}

async fn with_customers(sales: Vec<Sale>) -> laravel::Result<Vec<ListedSale>> {
    let customer_ids: Vec<u64> = sales.iter().filter_map(|sale| sale.customer_id).collect();
    let customers = Customer::query()
        .filter(Customer::id.is_in(&customer_ids))
        .get()
        .await?;

    Ok(sales
        .into_iter()
        .map(|sale| {
            let customer = customers
                .iter()
                .find(|customer| sale.customer_id == Some(customer.id))
                .map(|customer| customer.name.clone());

            ListedSale { sale, customer }
        })
        .collect())
}

async fn voiding_of(sale: &Sale) -> laravel::Result<Option<Voiding>> {
    let returned = StockMovement::query()
        .filter(StockMovement::sale_id.eq(sale.id))
        .filter(StockMovement::kind.eq(MovementKind::Batal))
        .first()
        .await?;
    let Some(returned) = returned else {
        return Ok(None);
    };

    Ok(Some(Voiding {
        by: User::find_or_fail(returned.user_id).await?.name,
        reason: returned.note,
    }))
}

fn open_a_shift_first() -> Redirect {
    redirect!(shifts::create).with("status", "Buka shift dulu sebelum berjualan.")
}
