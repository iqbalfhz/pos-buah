use laravel::http::NoContent;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::actions;
use crate::actions::sales::{OfflineSale, SaleLine};
use crate::models::{OfflinePass, PaymentMethod, Product, Shift};

#[laravel::input]
#[validate(authenticated)]
pub struct NewOfflineSale {
    #[validate(required)]
    uuid: Uuid,
    #[validate(required)]
    offline_pass: String,
    #[validate(required)]
    shift_uuid: Uuid,
    #[validate(required, min_value(1))]
    sequence: u32,
    #[validate(required)]
    created_at: Timestamp,
    #[validate(required)]
    payment_method: PaymentMethod,
    #[validate(required)]
    paid_amount: u32,
    /// The same rules as an online sale. Sales kept before bayar campuran have none.
    #[validate(
        min_value(1).message("Isi uang cash yang diterima."),
        prohibited_unless(payment_method, ["qris", "transfer"]).message("Bayar campuran hanya cash dengan QRIS atau transfer.")
    )]
    cash_part: Option<u32>,
    #[validate(max_value(100))]
    tax_percent: Option<u32>,
    /// The printed potongan per struk. Sales kept before it have none.
    cart_discount: Option<u32>,
    #[validate(required)]
    total: u32,
    /// The same limit as an online sale.
    #[validate(required, max_items(100).message("Satu transaksi paling banyak 100 baris."))]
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
    discount: Option<u32>,
}

/// The cashier screen that opens without internet. The service worker keeps a copy for everyone, so it
/// holds no data. The browser fills it in after the PIN.
pub async fn create() -> Page {
    inertia::render("OfflineSales/Create", props! {})
}

/// Takes in one sale the cashier's browser kept while offline. The browser forgets it only after a 204.
pub async fn store(Valid(input): Valid<NewOfflineSale>) -> laravel::Result<NoContent> {
    let Some(cashier) = OfflinePass::cashier(&input.offline_pass).await? else {
        invalid!(offline_pass => "Kasir transaksi ini tidak dikenali.");
    };
    let shift = Shift::query()
        .filter(Shift::uuid.eq(input.shift_uuid))
        .filter(Shift::user_id.eq(cashier.id))
        .first()
        .await?;
    let Some(shift) = shift else {
        invalid!(shift_uuid => "Shift transaksi ini tidak dikenali.");
    };
    let (lines, prices) = input
        .items
        .iter()
        .map(|item| {
            let line = SaleLine {
                product_id: item.product_id,
                quantity: item.quantity,
                discount: item.discount.unwrap_or(0),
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
        cash_part: input.cash_part,
        tax_percent: input.tax_percent.unwrap_or(0),
        cart_discount: input.cart_discount.unwrap_or(0),
        total: input.total,
        lines,
        prices,
    };
    actions::sales::record_offline(&shift, &sale).await?;

    Ok(NoContent)
}
