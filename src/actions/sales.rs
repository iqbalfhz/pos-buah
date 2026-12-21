use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::time::Dates;
use laravel::validation::invalid;

use crate::models::{
    MovementKind, PaymentMethod, Product, Sale, SaleItem, SellBy, Shift, StockMovement, User, round_total, store_now,
};

const TOO_LARGE: &str = "Jumlahnya terlalu besar. Periksa lagi angkanya.";
const RECEIPT_TIME_FORMAT: &str = "%d-%m-%y-%H%M";

pub struct SaleLine {
    pub product_id: u64,
    pub quantity: u32,
}

/// A line priced from its locked product, ready to be written.
struct PricedLine {
    product_id: u64,
    product_name: String,
    sell_by: SellBy,
    price: u32,
    unit_cost: u32,
    line_cost: i64,
    quantity: u32,
    subtotal: u32,
}

/// Prices every line on the server, then saves the sale, its items, and the stock they take, all or nothing.
pub async fn record(
    user: &User,
    shift: &Shift,
    lines: &[SaleLine],
    payment_method: PaymentMethod,
    paid_amount: Option<u32>,
) -> laravel::Result<Sale> {
    db::transaction(async |_| {
        let priced = price_lines(lines).await?;
        let total = sale_total(&priced)?;
        let paid_amount = paid_amount_for(payment_method, paid_amount, total)?;

        let sale = create!(Sale {
            number: next_number().await?,
            shift_id: shift.id,
            user_id: user.id,
            total,
            payment_method,
            paid_amount,
            change_amount: paid_amount - total,
        })
        .await?;

        for line in &priced {
            record_line(user, &sale, line).await?;
        }

        Ok(sale)
    })
    .await
}

/// Puts back the stock a sale took, at the value it left with. A sale can only be voided once.
pub async fn void(user: &User, sale: &Sale, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut sale = Sale::query().lock_for_update().find_or_fail(sale.id).await?;
        if sale.voided_at.is_some() {
            invalid!(reason => "Transaksi ini sudah dibatalkan.");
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

async fn price_lines(lines: &[SaleLine]) -> laravel::Result<Vec<PricedLine>> {
    let quantities = quantities_by_product(lines);
    let mut priced = Vec::with_capacity(lines.len());

    for (index, line) in lines.iter().enumerate() {
        let product = Product::query().lock_for_update().find_or_fail(line.product_id).await?;
        if !product.is_active {
            invalid!(format!("items.{index}.product_id") => "Produk ini sudah nonaktif.");
        }

        let price = product.price_for(quantities[&product.id]);
        let Ok(subtotal) = u32::try_from(product.subtotal(price, line.quantity)) else {
            invalid!(format!("items.{index}.quantity") => TOO_LARGE);
        };

        priced.push(PricedLine {
            product_id: product.id,
            sell_by: product.sell_by,
            price,
            unit_cost: product.avg_cost,
            line_cost: product.cost_of(line.quantity),
            quantity: line.quantity,
            subtotal,
            product_name: product.name,
        });
    }

    Ok(priced)
}

/// Total quantity of each product across the sale's lines, which decides wholesale prices.
fn quantities_by_product(lines: &[SaleLine]) -> HashMap<u64, i64> {
    let mut quantities = HashMap::new();

    for line in lines {
        *quantities.entry(line.product_id).or_insert(0) += i64::from(line.quantity);
    }

    quantities
}

fn sale_total(lines: &[PricedLine]) -> laravel::Result<u32> {
    let sum = lines.iter().map(|line| u64::from(line.subtotal)).sum();
    let Ok(total) = u32::try_from(round_total(sum)) else {
        invalid!(items => TOO_LARGE);
    };

    Ok(total)
}

/// QRIS and transfer pay the exact total. Cash must cover it, and the rest is change.
fn paid_amount_for(method: PaymentMethod, paid_amount: Option<u32>, total: u32) -> laravel::Result<u32> {
    if method != PaymentMethod::Cash {
        return Ok(total);
    }

    match paid_amount {
        Some(paid_amount) if paid_amount >= total => Ok(paid_amount),
        _ => invalid!(paid_amount => "Uang diterima kurang dari total."),
    }
}

/// The day's next receipt number, like 20-12-26-1030-0003. Voided sales keep their numbers, so they count.
async fn next_number() -> laravel::Result<String> {
    let now = store_now()?;
    let sold_today = Sale::query()
        .filter(Sale::created_at.ge(now.start_of_day()?.timestamp()))
        .count()
        .await?;

    Ok(format!("{}-{:04}", now.format(RECEIPT_TIME_FORMAT), sold_today + 1))
}

async fn record_line(user: &User, sale: &Sale, line: &PricedLine) -> laravel::Result<()> {
    create!(SaleItem {
        sale_id: sale.id,
        product_id: line.product_id,
        product_name: line.product_name.as_str(),
        sell_by: line.sell_by,
        price: line.price,
        cost: line.unit_cost,
        quantity: line.quantity,
        subtotal: line.subtotal,
    })
    .await?;

    create!(StockMovement {
        product_id: line.product_id,
        user_id: user.id,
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
