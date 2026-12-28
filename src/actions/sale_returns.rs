use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::actions::sales::{bill_from, owes_less_than};
use crate::actions::shifts;
use crate::models::{
    MovementKind, PaymentMethod, Product, Sale, SaleItem, SaleReturn, SaleReturnItem, Settings, Shift, StockMovement,
    User,
};

/// Part of a sale's line the customer brought back.
pub struct ReturnedLine {
    pub sale_item_id: u64,
    pub quantity: u32,
    /// Thrown away rather than put back in stock.
    pub discarded: bool,
}

/// A returned line, with what its sale item's subtotal and stock value drop by.
struct TakenBack<'a> {
    item: &'a SaleItem,
    quantity: u32,
    subtotal: u32,
    cost: i64,
    discarded: bool,
}

/// What a return pays back, with the tax that is part of it.
struct Refund {
    amount: u32,
    tax: u32,
}

/// Takes `lines` back from a sale and pays back what its total drops by, the way it was paid.
/// Karyawan pay cash from their own drawer, and pemilik choose the running drawer or outside it.
/// The fruit goes back in stock, or out again as thrown away, at the value it left with.
pub async fn record(
    user: &User,
    sale: &Sale,
    lines: &[ReturnedLine],
    reason: &str,
    from_drawer: Option<bool>,
) -> laravel::Result<SaleReturn> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let sale = Sale::query().lock_for_update().find_or_fail(sale.id).await?;
        reject_closed(&sale)?;
        let items = sale.items().await?;
        let mut left = left_of(&items).await?;
        let taken = take_back(&items, &mut left, lines)?;
        let refund = refund_of(&sale, &items, &left).await?;
        if owes_less_than(&sale, refund.amount).await? {
            invalid!(refund => "Bon ini sudah dibayar, jadi utangnya tidak cukup untuk dikurangi. Batalkan dulu pembayarannya.");
        }

        let sale_return = create!(SaleReturn {
            sale_id: sale.id,
            user_id: user.id,
            shift_id: refund_drawer(user, &sale, refund.amount, from_drawer).await?,
            refund: refund.amount,
            tax: refund.tax,
            reason,
        })
        .await?;
        for line in &taken {
            record_line(user, &sale, &sale_return, line).await?;
        }

        Ok(sale_return)
    })
    .await
}

/// What is left of each line of the sale after its earlier returns, by sale item.
pub async fn left_of(items: &[SaleItem]) -> laravel::Result<HashMap<u64, u32>> {
    let returned = SaleReturnItem::query()
        .filter(SaleReturnItem::sale_item_id.is_in(items.iter().map(|item| item.id)))
        .get()
        .await?;
    let mut left: HashMap<u64, u32> = items.iter().map(|item| (item.id, item.quantity)).collect();

    for line in &returned {
        *left.entry(line.sale_item_id).or_default() -= line.quantity;
    }

    Ok(left)
}

/// A voided sale has nothing left to return, and an order's pickup is voided whole, so its deposit
/// goes back the way it came.
fn reject_closed(sale: &Sale) -> laravel::Result<()> {
    if sale.voided_at.is_some() {
        invalid!(items => "Transaksi ini sudah dibatalkan.");
    }
    if sale.order_id.is_some() {
        invalid!(items => "Pengambilan pesanan tidak bisa diretur sebagian. Batalkan transaksinya kalau perlu.");
    }

    Ok(())
}

/// Takes each line off what is left of its sale item, so the same item twice can't take more than it has.
fn take_back<'a>(
    items: &'a [SaleItem],
    left: &mut HashMap<u64, u32>,
    lines: &[ReturnedLine],
) -> laravel::Result<Vec<TakenBack<'a>>> {
    let mut taken = Vec::new();

    for (index, line) in lines.iter().enumerate() {
        if line.quantity == 0 {
            continue;
        }
        let Some(item) = items.iter().find(|item| item.id == line.sale_item_id) else {
            invalid!(format!("items.{index}.sale_item_id") => "Barang ini bukan dari struk ini.");
        };
        let before = left[&item.id];
        let Some(after) = before.checked_sub(line.quantity) else {
            invalid!(format!("items.{index}.quantity") => "Lebih dari sisa barang ini di struk.");
        };
        left.insert(item.id, after);

        taken.push(TakenBack {
            item,
            quantity: line.quantity,
            subtotal: subtotal_between(item, before, after),
            cost: item.cost_of(before) - item.cost_of(after),
            discarded: line.discarded,
        });
    }

    if taken.is_empty() {
        invalid!(items => "Isi jumlah barang yang diretur.");
    }

    Ok(taken)
}

/// Dropping fractions of a rupiah can make a line a rupiah cheaper with more fruit, which is no refund.
fn subtotal_between(item: &SaleItem, before: u32, after: u32) -> u32 {
    let dropped = item.subtotal_of(before).saturating_sub(item.subtotal_of(after));

    u32::try_from(dropped).expect("part of a line fits in the line's own subtotal")
}

/// What is left is billed again at the receipt's tax, and the customer gets back what the total drops by.
/// An offline receipt that arrives late can lower a returned sale's total below what came back already,
/// so nothing is left to pay back then.
async fn refund_of(sale: &Sale, items: &[SaleItem], left: &HashMap<u64, u32>) -> laravel::Result<Refund> {
    let earlier = sale.returns().await?;
    let refunded: u32 = earlier.iter().map(|sale_return| sale_return.refund).sum();
    let tax_refunded: u32 = earlier.iter().map(|sale_return| sale_return.tax).sum();
    let items_total: u64 = items.iter().map(|item| item.subtotal_of(left[&item.id])).sum();
    let bill = bill_from(items_total, sale.tax_percent)?;

    Ok(Refund {
        amount: sale.total.saturating_sub(refunded).saturating_sub(bill.total),
        tax: sale.tax.saturating_sub(tax_refunded).saturating_sub(bill.tax),
    })
}

/// The shift whose drawer pays cash back, or `None` when the sale wasn't cash or pemilik pay from
/// outside the drawer. Karyawan only return sales of their open shift, so it's that drawer.
async fn refund_drawer(
    user: &User,
    sale: &Sale,
    refund: u32,
    from_drawer: Option<bool>,
) -> laravel::Result<Option<u64>> {
    if sale.payment_method != PaymentMethod::Cash {
        return Ok(None);
    }
    if user.is_pemilik() {
        return shifts::paying_drawer(from_drawer, refund).await;
    }

    let shift = Shift::find_or_fail(sale.shift_id).await?;
    if i64::from(refund) > shift.expected_cash().await? {
        invalid!(refund => "Uang retur lebih dari uang yang seharusnya ada di laci.");
    }

    Ok(Some(shift.id))
}

async fn record_line(user: &User, sale: &Sale, sale_return: &SaleReturn, line: &TakenBack<'_>) -> laravel::Result<()> {
    create!(SaleReturnItem {
        sale_return_id: sale_return.id,
        sale_item_id: line.item.id,
        quantity: line.quantity,
        subtotal: line.subtotal,
        cost: line.cost,
        discarded: line.discarded,
    })
    .await?;
    create!(StockMovement {
        product_id: line.item.product_id,
        user_id: user.id,
        sale_id: sale.id,
        kind: MovementKind::Retur,
        quantity: i64::from(line.quantity),
        cost: line.cost,
        note: sale_return.reason.as_str(),
    })
    .await?;

    if line.discarded {
        return throw_away(user, sale, sale_return, line).await;
    }

    let product = Product::query().filter(Product::id.eq(line.item.product_id));
    update!(product { stock += i64::from(line.quantity) }).await?;

    Ok(())
}

/// Out of stock again as soon as it came back, so the stock stays as it was.
async fn throw_away(user: &User, sale: &Sale, sale_return: &SaleReturn, line: &TakenBack<'_>) -> laravel::Result<()> {
    create!(StockMovement {
        product_id: line.item.product_id,
        user_id: user.id,
        kind: MovementKind::Terbuang,
        quantity: -i64::from(line.quantity),
        cost: -line.cost,
        note: format!("Retur {}: {}", sale.number, sale_return.reason),
    })
    .await?;

    Ok(())
}
