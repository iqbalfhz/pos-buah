use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp, ZonedDateTime};
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{
    Customer, Markdown, MovementKind, Order, PaymentMethod, Product, STORE_TIMEZONE, Sale, SaleItem, SellBy, Settings,
    Shift, StockMovement, User, round_total, store_now,
};

const TOO_LARGE: &str = "Jumlahnya terlalu besar. Periksa lagi angkanya.";
const RECEIPT_TIME_FORMAT: &str = "%d-%m-%y-%H%M";

pub struct SaleLine {
    pub product_id: u64,
    pub quantity: u32,
    /// Taken off the whole line, in rupiah.
    pub discount: u32,
}

/// How the customer pays for a sale at the cashier.
pub struct Payment {
    pub method: PaymentMethod,
    /// Cash handed over for a cash sale, which must cover the total.
    pub paid_amount: Option<u32>,
    /// Paid in cash when the rest goes by QRIS or transfer (bayar campuran).
    pub cash_part: Option<u32>,
    /// Who owes a bon.
    pub customer_id: Option<u64>,
}

/// A sale the cashier's browser priced and printed while the connection was down.
pub struct OfflineSale {
    pub uuid: Uuid,
    pub sequence: u32,
    pub sold_at: Timestamp,
    pub payment_method: PaymentMethod,
    pub paid_amount: u32,
    /// Paid in cash when the rest went by QRIS or transfer.
    pub cash_part: Option<u32>,
    /// The printed tax.
    pub tax_percent: u32,
    /// The printed potongan per struk.
    pub cart_discount: u32,
    pub total: u32,
    pub lines: Vec<SaleLine>,
    /// The printed price of each line.
    pub prices: Vec<u32>,
}

/// The store day's last receipt, which the cashier's browser counts on from when offline.
#[derive(Serialize)]
pub struct LastReceipt {
    day: Date,
    sequence: u64,
}

/// A line whose product stays locked until the sale is saved.
struct LockedLine {
    product: Product,
    quantity: u32,
    discount: u32,
}

/// A line priced from its locked product, ready to be written.
pub(super) struct PricedLine {
    pub(super) product_id: u64,
    pub(super) product_name: String,
    pub(super) sell_by: SellBy,
    pub(super) price: u32,
    unit_cost: u32,
    line_cost: i64,
    pub(super) quantity: u32,
    full_price: u32,
    pub(super) discount: u32,
    /// The line's share of the potongan per struk.
    cart_discount: u32,
    pub(super) subtotal: u32,
    is_markdown: bool,
}

/// What the customer owes, with the tax that is part of it.
pub(super) struct Bill {
    pub(super) tax: u32,
    pub(super) total: u32,
}

/// The customer a bon sale goes to, and what they owe with it.
struct Bon {
    customer_id: u64,
    debt: u32,
}

/// Prices every line on the server, then saves the sale, its items, and the stock they take, all or nothing.
/// `cart_discount` is the potongan per struk, in rupiah. A `uuid` that was saved before returns that sale.
pub async fn record(
    user: &User,
    shift: &Shift,
    uuid: Uuid,
    lines: &[SaleLine],
    cart_discount: u32,
    payment: &Payment,
) -> laravel::Result<Sale> {
    db::transaction(async |_| {
        let settings = Settings::hold().await?;
        if let Some(sale) = sale_with(uuid).await? {
            return Ok(sale);
        }

        let (priced, bill) = quote(user, &settings, lines, cart_discount, &Markdown::prices().await?).await?;
        let payment_method = payment.method;
        let paid_amount = paid_amount_for(payment_method, payment.paid_amount, bill.total)?;
        let cash_part = cash_part_for(payment.cash_part, bill.total)?;
        let bon = match (payment_method, payment.customer_id) {
            (PaymentMethod::Bon, Some(customer_id)) => Some(bon_for(customer_id, bill.total).await?),
            (PaymentMethod::Bon, None) => invalid!(customer_id => "Pilih pelanggan untuk bon."),
            _ => None,
        };

        let sale = create!(Sale {
            uuid: uuid,
            number: next_number().await?,
            shift_id: shift.id,
            user_id: user.id,
            tax_percent: settings.tax_percent,
            tax: bill.tax,
            total: bill.total,
            payment_method,
            paid_amount,
            change_amount: paid_amount - bill.total,
            cash_part,
            customer_id: bon.as_ref().map(|bon| bon.customer_id),
            customer_debt: bon.map(|bon| bon.debt),
        })
        .await?;
        record_lines(&sale, &priced).await?;

        Ok(sale)
    })
    .await
}

/// Saves an offline sale as it was printed, and flags it when the server's own numbers disagree.
/// Sending the same sale again changes nothing.
pub async fn record_offline(shift: &Shift, offline: &OfflineSale) -> laravel::Result<()> {
    if offline.payment_method == PaymentMethod::Bon {
        invalid!(payment_method => "Bon hanya bisa saat online.");
    }

    db::transaction(async |_| {
        let settings = Settings::hold().await?;
        let saved = sale_with(offline.uuid).await?;
        if saved.as_ref().is_some_and(|sale| sale.user_id != shift.user_id) {
            invalid!(uuid => "Transaksi ini milik kasir lain.");
        }
        if saved.as_ref().is_some_and(|sale| sale.is_offline) {
            return Ok(());
        }

        let number = offline_number(offline)?;
        if Sale::query().filter(Sale::number.eq(&number)).exists().await? {
            invalid!(sequence => "Nomor struk ini sudah dipakai transaksi lain.");
        }

        match saved {
            Some(sale) => take_offline_receipt(sale, offline, number).await,
            None => save_offline(shift, offline, number, &settings).await,
        }
    })
    .await
}

/// The last receipt sequence of `now`'s store day. Voided sales keep their numbers, so they count.
pub async fn last_receipt(now: &ZonedDateTime) -> laravel::Result<LastReceipt> {
    let sequence = Sale::query()
        .filter(Sale::created_at.ge(now.start_of_day()?.timestamp()))
        .count()
        .await?;

    Ok(LastReceipt {
        day: now.date(),
        sequence,
    })
}

/// Puts back the stock a sale took, at the value it left with. A sale can only be voided once, and
/// not after part of it came back, since the money and stock of that return stay as they were.
pub async fn void(user: &User, sale: &Sale, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let mut sale = Sale::query().lock_for_update().find_or_fail(sale.id).await?;
        if sale.voided_at.is_some() {
            invalid!(reason => "Transaksi ini sudah dibatalkan.");
        }
        if !sale.returns().await?.is_empty() {
            invalid!(reason => "Transaksi ini sudah pernah diretur, jadi tidak bisa dibatalkan. Retur saja sisa barangnya.");
        }
        if owes_less_than(&sale, sale.total).await? {
            invalid!(reason => "Bon ini sudah dibayar. Batalkan dulu pembayarannya, lalu kembalikan uangnya ke pelanggan.");
        }
        update!(sale {
            voided_at: laravel::now()
        })
        .await?;

        let sold = StockMovement::query()
            .filter(StockMovement::sale_id.eq(sale.id))
            .order_by(StockMovement::id)
            .get()
            .await?;
        for movement in &sold {
            return_stock(user, movement, reason).await?;
        }

        Ok(())
    })
    .await
}

/// Prices `lines` at today's prices, and at the obral in `markdowns` where cheaper, less the potongan
/// `cart_discount`, with the checks a sale at the cashier gets.
pub(super) async fn quote(
    user: &User,
    settings: &Settings,
    lines: &[SaleLine],
    cart_discount: u32,
    markdowns: &HashMap<u64, u32>,
) -> laravel::Result<(Vec<PricedLine>, Bill)> {
    let lines = lock_lines(lines).await?;
    reject_inactive(&lines)?;
    let mut priced = price_lines(&lines, &current_prices(&lines, markdowns), markdowns)?;
    reject_excess_discounts(&priced)?;
    reject_excess_cart_discount(&priced, cart_discount)?;
    share_cart_discount(&mut priced, cart_discount);
    if exceeds_discount_limit(user, settings, &priced) {
        let limit = settings.max_discount_percent;
        invalid!(items => format!("Diskon dari karyawan paling banyak {limit}% dari belanjaan."));
    }
    let bill = bill_for(&priced, settings.tax_percent)?;

    Ok((priced, bill))
}

/// Sells `order` at the prices it was ordered at, even if its products changed or stopped selling
/// since. Its deposit paid part of the total before, so only the rest is paid now.
pub(super) async fn record_pickup(
    user: &User,
    shift: &Shift,
    order: &Order,
    payment_method: Option<PaymentMethod>,
    paid_amount: Option<u32>,
) -> laravel::Result<Sale> {
    let items = order.items().await?;
    let lines: Vec<SaleLine> = items
        .iter()
        .map(|item| SaleLine {
            product_id: item.product_id,
            quantity: item.quantity,
            discount: item.discount,
        })
        .collect();
    let prices: Vec<u32> = items.iter().map(|item| item.price).collect();
    let priced = price_lines(&lock_lines(&lines).await?, &prices, &HashMap::new())?;
    let (payment_method, paid_amount) = pickup_payment(order, payment_method, paid_amount)?;

    let sale = create!(Sale {
        number: next_number().await?,
        shift_id: shift.id,
        user_id: user.id,
        tax_percent: order.tax_percent,
        tax: order.tax,
        total: order.total,
        payment_method,
        paid_amount,
        change_amount: paid_amount - order.rest(),
        order_id: order.id,
        deposit: order.deposit,
        shipping_fee: order.shipping_fee,
    })
    .await?;
    record_lines(&sale, &priced).await?;

    Ok(sale)
}

/// What is paid for the rest of an order. A deposit that covered it all leaves nothing to pay, and the
/// sale goes by the deposit's method.
fn pickup_payment(
    order: &Order,
    payment_method: Option<PaymentMethod>,
    paid_amount: Option<u32>,
) -> laravel::Result<(PaymentMethod, u32)> {
    if order.rest() == 0 {
        return Ok((order.deposit_method.unwrap_or(PaymentMethod::Cash), 0));
    }

    let Some(payment_method) = payment_method else {
        invalid!(payment_method => "Pilih cara bayar sisanya.");
    };

    Ok((
        payment_method,
        paid_amount_for(payment_method, paid_amount, order.rest())?,
    ))
}

/// Whether a bon sale's customer owes less than `amount`, having paid part of it off already, so
/// taking `amount` off their debt would leave them owing less than nothing.
pub(super) async fn owes_less_than(sale: &Sale, amount: u32) -> laravel::Result<bool> {
    let Some(customer) = sale.customer().await? else {
        return Ok(false);
    };

    Ok(customer.debt().await? < i64::from(amount))
}

async fn sale_with(uuid: Uuid) -> laravel::Result<Option<Sale>> {
    Sale::query().filter(Sale::uuid.eq(uuid)).first().await
}

async fn save_offline(
    shift: &Shift,
    offline: &OfflineSale,
    number: String,
    settings: &Settings,
) -> laravel::Result<()> {
    let cashier = User::find_or_fail(shift.user_id).await?;
    let lines = lock_lines(&offline.lines).await?;
    // Like the usual prices, obral is what runs when the sale arrives, not when it was printed.
    let markdowns = Markdown::prices().await?;
    let mut printed = price_lines(&lines, &offline.prices, &markdowns)?;
    reject_excess_discounts(&printed)?;
    reject_excess_cart_discount(&printed, offline.cart_discount)?;
    share_cart_discount(&mut printed, offline.cart_discount);
    let mut current = price_lines(&lines, &current_prices(&lines, &markdowns), &markdowns)?;
    share_cart_discount(&mut current, offline.cart_discount);
    let recalculated_total = bill_for(&current, settings.tax_percent)?.total;
    // The customer already left with the fruit, so pemilik only get to look at these.
    let needs_review = offline.total != recalculated_total
        || exceeds_discount_limit(&cashier, settings, &current)
        || !shift.covers(offline.sold_at)?;
    let paid_amount = paid_amount_for(offline.payment_method, Some(offline.paid_amount), offline.total)?;
    let cash_part = cash_part_for(offline.cash_part, offline.total)?;

    let sale = create!(Sale {
        uuid: offline.uuid,
        number,
        shift_id: shift.id,
        user_id: cashier.id,
        tax_percent: offline.tax_percent,
        tax: bill_for(&printed, offline.tax_percent)?.tax,
        total: offline.total,
        payment_method: offline.payment_method,
        paid_amount,
        change_amount: paid_amount - offline.total,
        cash_part,
        is_offline: true,
        needs_review: needs_review,
        recalculated_total: recalculated_total,
        created_at: offline.sold_at.min(laravel::now().timestamp()),
    })
    .await?;

    record_lines(&sale, &printed).await
}

/// This sale was saved online but the answer never reached the browser, so the customer holds the
/// offline receipt. Its number, total, and payment replace the ones nobody saw. A bon nobody saw is
/// never owed, since offline sales can't be bon.
async fn take_offline_receipt(mut sale: Sale, offline: &OfflineSale, number: String) -> laravel::Result<()> {
    let recalculated_total = sale.total;
    let paid_amount = paid_amount_for(offline.payment_method, Some(offline.paid_amount), offline.total)?;
    let cash_part = cash_part_for(offline.cash_part, offline.total)?;

    update!(sale {
        number,
        total: offline.total,
        payment_method: offline.payment_method,
        paid_amount,
        change_amount: paid_amount - offline.total,
        cash_part,
        customer_id: None,
        customer_debt: None,
        is_offline: true,
        needs_review: offline.total != recalculated_total,
        recalculated_total: recalculated_total,
    })
    .await?;

    Ok(())
}

async fn lock_lines(lines: &[SaleLine]) -> laravel::Result<Vec<LockedLine>> {
    let mut locked = Vec::with_capacity(lines.len());

    for line in lines {
        locked.push(LockedLine {
            product: Product::query().lock_for_update().find_or_fail(line.product_id).await?,
            quantity: line.quantity,
            discount: line.discount,
        });
    }

    Ok(locked)
}

fn reject_inactive(lines: &[LockedLine]) -> laravel::Result<()> {
    if let Some(index) = lines.iter().position(|line| !line.product.is_active) {
        invalid!(format!("items.{index}.product_id") => "Produk ini sudah nonaktif.");
    }

    Ok(())
}

/// Each line's price today, or its obral where cheaper. Wholesale depends on the product's total quantity
/// across the lines.
fn current_prices(lines: &[LockedLine], markdowns: &HashMap<u64, u32>) -> Vec<u32> {
    let mut quantities: HashMap<u64, i64> = HashMap::new();

    for line in lines {
        *quantities.entry(line.product.id).or_insert(0) += i64::from(line.quantity);
    }

    lines
        .iter()
        .map(|line| {
            let usual = line.product.price_for(quantities[&line.product.id]);

            markdowns
                .get(&line.product.id)
                .map_or(usual, |&markdown| markdown.min(usual))
        })
        .collect()
}

/// A line priced at its product's obral in `markdowns` counts as sold at obral.
fn price_lines(
    lines: &[LockedLine],
    prices: &[u32],
    markdowns: &HashMap<u64, u32>,
) -> laravel::Result<Vec<PricedLine>> {
    let mut priced = Vec::with_capacity(lines.len());

    for (index, (line, &price)) in lines.iter().zip(prices).enumerate() {
        let LockedLine {
            product,
            quantity,
            discount,
        } = line;
        let Ok(full_price) = u32::try_from(product.full_price(price, *quantity)) else {
            invalid!(format!("items.{index}.quantity") => TOO_LARGE);
        };

        priced.push(PricedLine {
            product_id: product.id,
            product_name: product.name.clone(),
            sell_by: product.sell_by,
            price,
            unit_cost: product.avg_cost,
            line_cost: product.cost_of(*quantity),
            quantity: *quantity,
            full_price,
            discount: *discount,
            cart_discount: 0,
            subtotal: full_price.saturating_sub(*discount),
            is_markdown: markdowns.get(&product.id) == Some(&price),
        });
    }

    Ok(priced)
}

fn reject_excess_discounts(lines: &[PricedLine]) -> laravel::Result<()> {
    if let Some(index) = lines.iter().position(|line| line.discount > line.full_price) {
        invalid!(format!("items.{index}.discount") => "Diskonnya lebih besar dari harga barangnya.");
    }

    Ok(())
}

fn reject_excess_cart_discount(lines: &[PricedLine], cart_discount: u32) -> laravel::Result<()> {
    if u64::from(cart_discount) > items_total_of(lines) {
        invalid!(cart_discount => "Potongannya lebih besar dari belanjaannya.");
    }

    Ok(())
}

/// Shares the potongan across the lines by what each comes to, so returns and each product's sales
/// keep their part of it. The rupiah left over after dividing go to the first lines. Prices that fell
/// since an offline sale can leave less than its potongan, which then takes all of it.
fn share_cart_discount(lines: &mut [PricedLine], cart_discount: u32) {
    let items_total = items_total_of(lines);
    let cart_discount = u64::from(cart_discount).min(items_total);
    if cart_discount == 0 {
        return;
    }

    let mut left_over = cart_discount;
    for line in lines.iter_mut() {
        let share = cart_discount * u64::from(line.subtotal) / items_total;
        line.cart_discount = u32::try_from(share).expect("a share is at most its line's subtotal");
        left_over -= share;
    }
    let left_over = usize::try_from(left_over).expect("fewer rupiah are left over than there are lines");
    for line in lines
        .iter_mut()
        .filter(|line| line.cart_discount < line.subtotal)
        .take(left_over)
    {
        line.cart_discount += 1;
    }
    for line in lines.iter_mut() {
        line.subtotal -= line.cart_discount;
    }
}

/// The limit covers the whole sale, potongan included, so one bruised fruit may still get a big discount.
fn exceeds_discount_limit(cashier: &User, settings: &Settings, lines: &[PricedLine]) -> bool {
    let discounts: u64 = lines
        .iter()
        .map(|line| u64::from(line.discount) + u64::from(line.cart_discount))
        .sum();
    let full_price: u64 = lines.iter().map(|line| u64::from(line.full_price)).sum();

    !cashier.is_pemilik() && discounts * 100 > full_price * u64::from(settings.max_discount_percent)
}

fn bill_for(lines: &[PricedLine], tax_percent: u32) -> laravel::Result<Bill> {
    bill_from(items_total_of(lines), tax_percent)
}

fn items_total_of(lines: &[PricedLine]) -> u64 {
    lines.iter().map(|line| u64::from(line.subtotal)).sum()
}

/// Tax comes on top of the discounted prices, without its fraction of a rupiah.
pub(super) fn bill_from(items_total: u64, tax_percent: u32) -> laravel::Result<Bill> {
    let tax = items_total * u64::from(tax_percent) / 100;
    let (Ok(tax), Ok(total)) = (u32::try_from(tax), u32::try_from(round_total(items_total + tax))) else {
        invalid!(items => TOO_LARGE);
    };

    Ok(Bill { tax, total })
}

/// Checks the bon against the customer's limit. Sales are saved one at a time, so the debt can't
/// change in between.
async fn bon_for(customer_id: u64, total: u32) -> laravel::Result<Bon> {
    let customer = Customer::find_or_fail(customer_id).await?;
    if !customer.is_active {
        invalid!(customer_id => "Pelanggan ini sudah nonaktif, jadi tidak bisa bon.");
    }

    let debt = customer.debt().await? + i64::from(total);
    if customer.debt_limit.is_some_and(|limit| debt > i64::from(limit)) {
        invalid!(customer_id => format!("Bon ini lewat batas utang {}.", customer.name));
    }
    let Ok(debt) = u32::try_from(debt) else {
        invalid!(customer_id => TOO_LARGE);
    };

    Ok(Bon { customer_id, debt })
}

/// Cash must cover the total, and the rest is change. QRIS, transfer, and bon settle the exact total.
fn paid_amount_for(method: PaymentMethod, paid_amount: Option<u32>, total: u32) -> laravel::Result<u32> {
    if method != PaymentMethod::Cash {
        return Ok(total);
    }

    match paid_amount {
        Some(paid_amount) if paid_amount >= total => Ok(paid_amount),
        _ => invalid!(paid_amount => "Uang diterima kurang dari total."),
    }
}

/// What a split payment paid in cash. It must leave something for QRIS or transfer, or the sale was paid
/// in cash. Without one, nothing was.
fn cash_part_for(cash_part: Option<u32>, total: u32) -> laravel::Result<u32> {
    match cash_part {
        None => Ok(0),
        Some(cash_part) if cash_part < total => Ok(cash_part),
        Some(_) => invalid!(cash_part => "Uang cash harus kurang dari total. Kalau cukup, pilih Tunai."),
    }
}

/// The day's next receipt number, like 20-12-26-1030-0003.
async fn next_number() -> laravel::Result<String> {
    let now = store_now()?;
    let last = last_receipt(&now).await?;

    Ok(format!("{}-{:04}", now.format(RECEIPT_TIME_FORMAT), last.sequence + 1))
}

/// The number the browser printed, like 20-12-26-1030-OFF-0004.
fn offline_number(offline: &OfflineSale) -> laravel::Result<String> {
    let sold_at = offline.sold_at.in_tz(STORE_TIMEZONE)?;

    Ok(format!(
        "{}-OFF-{:04}",
        sold_at.format(RECEIPT_TIME_FORMAT),
        offline.sequence
    ))
}

async fn record_lines(sale: &Sale, lines: &[PricedLine]) -> laravel::Result<()> {
    for line in lines {
        record_line(sale, line).await?;
    }

    Ok(())
}

async fn record_line(sale: &Sale, line: &PricedLine) -> laravel::Result<()> {
    create!(SaleItem {
        sale_id: sale.id,
        product_id: line.product_id,
        product_name: line.product_name.as_str(),
        sell_by: line.sell_by,
        price: line.price,
        cost: line.unit_cost,
        quantity: line.quantity,
        discount: line.discount,
        cart_discount: line.cart_discount,
        subtotal: line.subtotal,
        is_markdown: line.is_markdown,
    })
    .await?;

    create!(StockMovement {
        product_id: line.product_id,
        user_id: sale.user_id,
        sale_id: sale.id,
        kind: MovementKind::Terjual,
        quantity: -i64::from(line.quantity),
        cost: -line.line_cost,
    })
    .await?;

    let product = Product::query().filter(Product::id.eq(line.product_id));
    update!(product { stock -= i64::from(line.quantity) }).await?;

    Ok(())
}

async fn return_stock(user: &User, sold: &StockMovement, reason: &str) -> laravel::Result<()> {
    create!(StockMovement {
        product_id: sold.product_id,
        user_id: user.id,
        sale_id: sold.sale_id,
        kind: MovementKind::Batal,
        quantity: -sold.quantity,
        cost: -sold.cost,
        note: reason,
    })
    .await?;

    let product = Product::query().filter(Product::id.eq(sold.product_id));
    update!(product { stock -= sold.quantity }).await?;

    Ok(())
}
