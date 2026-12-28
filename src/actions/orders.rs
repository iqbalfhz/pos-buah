use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::actions::sales::{self, SaleLine};
use crate::models::{DepositOutcome, Order, OrderItem, PaymentMethod, Sale, Settings, Shift, User, store_now};

pub struct NewOrder {
    pub customer_name: String,
    pub phone: Option<String>,
    pub pickup_on: Date,
    pub note: Option<String>,
    pub lines: Vec<SaleLine>,
    pub deposit: u32,
    pub deposit_method: Option<PaymentMethod>,
}

/// Prices the order the way the cashier would today, and keeps those prices until it's picked up.
/// A cash deposit goes into `shift`'s drawer, so it needs one. Nothing is sold yet.
pub async fn record(user: &User, shift: Option<&Shift>, new: &NewOrder) -> laravel::Result<Order> {
    if new.pickup_on < store_now()?.date() {
        invalid!(pickup_on => "Tanggal ambil sudah lewat.");
    }
    let deposit_method = deposit_method_of(new)?;
    let shift_id = cash_drawer(deposit_method, shift)?;

    db::transaction(async |_| {
        let settings = Settings::hold().await?;
        let (lines, bill) = sales::quote(user, &settings, &new.lines).await?;
        if new.deposit > bill.total {
            invalid!(deposit => "DP lebih dari total pesanan.");
        }

        let order = create!(Order {
            customer_name: new.customer_name.as_str(),
            phone: new.phone.as_deref(),
            pickup_on: new.pickup_on,
            note: new.note.as_deref(),
            tax_percent: settings.tax_percent,
            tax: bill.tax,
            total: bill.total,
            deposit: new.deposit,
            deposit_method,
            shift_id,
            user_id: user.id,
        })
        .await?;
        for line in &lines {
            create!(OrderItem {
                order_id: order.id,
                product_id: line.product_id,
                product_name: line.product_name.as_str(),
                sell_by: line.sell_by,
                price: line.price,
                quantity: line.quantity,
                discount: line.discount,
                subtotal: line.subtotal,
            })
            .await?;
        }

        Ok(order)
    })
    .await
}

/// Sells the order to whoever picks it up, in their shift. Sales wait for each other, so an order
/// can't be picked up twice.
pub async fn pick_up(
    user: &User,
    shift: Option<&Shift>,
    order: &Order,
    payment_method: Option<PaymentMethod>,
    paid_amount: Option<u32>,
) -> laravel::Result<Sale> {
    let Some(shift) = shift else {
        invalid!(order => "Buka shift dulu, karena pesanan yang diambil dicatat sebagai transaksi shift.");
    };

    db::transaction(async |_| {
        Settings::hold().await?;
        let order = Order::query().lock_for_update().find_or_fail(order.id).await?;
        reject_closed(&order).await?;

        sales::record_pickup(user, shift, &order, payment_method, paid_amount).await
    })
    .await
}

/// Cancels a waiting order. Its deposit goes back, from the running drawer or from outside it, or the
/// store keeps it.
pub async fn cancel(
    user: &User,
    order: &Order,
    reason: &str,
    outcome: Option<DepositOutcome>,
    from_drawer: Option<bool>,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let mut order = Order::query().lock_for_update().find_or_fail(order.id).await?;
        reject_closed(&order).await?;
        let outcome = outcome_of(&order, outcome)?;
        let refund_shift_id = refund_drawer(&order, outcome, from_drawer).await?;

        update!(order {
            cancelled_at: laravel::now(),
            cancelled_by: user.id,
            cancel_reason: reason,
            deposit_outcome: outcome,
            refund_shift_id: refund_shift_id,
        })
        .await?;

        Ok(())
    })
    .await
}

/// A deposit needs a method, and no deposit has none.
fn deposit_method_of(new: &NewOrder) -> laravel::Result<Option<PaymentMethod>> {
    match (new.deposit, new.deposit_method) {
        (0, _) => Ok(None),
        (_, None) => invalid!(deposit_method => "Pilih cara bayar DP."),
        (_, method) => Ok(method),
    }
}

/// The shift whose drawer takes a cash deposit.
fn cash_drawer(deposit_method: Option<PaymentMethod>, shift: Option<&Shift>) -> laravel::Result<Option<u64>> {
    if deposit_method != Some(PaymentMethod::Cash) {
        return Ok(None);
    }

    let Some(shift) = shift else {
        invalid!(deposit_method => "Buka shift dulu untuk menerima DP tunai, karena uangnya masuk laci.");
    };

    Ok(Some(shift.id))
}

/// Only a waiting order can be picked up or cancelled.
async fn reject_closed(order: &Order) -> laravel::Result<()> {
    if order.cancelled_at.is_some() {
        invalid!(order => "Pesanan ini sudah dibatalkan.");
    }
    if order.pickup().await?.is_some() {
        invalid!(order => "Pesanan ini sudah diambil.");
    }

    Ok(())
}

/// A deposit is either paid back or kept. Without one there is nothing to choose.
fn outcome_of(order: &Order, outcome: Option<DepositOutcome>) -> laravel::Result<Option<DepositOutcome>> {
    match (order.deposit, outcome) {
        (0, _) => Ok(None),
        (_, None) => invalid!(deposit_outcome => "Pilih DP dikembalikan atau hangus."),
        (_, outcome) => Ok(outcome),
    }
}

/// The running shift whose drawer pays a deposit back, or `None` when it's paid from outside the drawer.
async fn refund_drawer(
    order: &Order,
    outcome: Option<DepositOutcome>,
    from_drawer: Option<bool>,
) -> laravel::Result<Option<u64>> {
    if outcome != Some(DepositOutcome::Dikembalikan) {
        return Ok(None);
    }

    match from_drawer {
        None => invalid!(from_drawer => "Pilih dari laci atau di luar laci."),
        Some(false) => Ok(None),
        Some(true) => {
            let Some(shift) = Shift::running().await? else {
                invalid!(from_drawer => "Belum ada shift yang buka, jadi laci belum dipakai. Pilih di luar laci.");
            };
            if i64::from(order.deposit) > shift.expected_cash().await? {
                invalid!(from_drawer => "Lebih dari uang yang seharusnya ada di laci.");
            }

            Ok(Some(shift.id))
        }
    }
}
