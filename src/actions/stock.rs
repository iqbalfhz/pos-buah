use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{MovementKind, Product, SellBy, Settings, Shift, StockMovement, StockPayment, Supplier, User};

const COST_TOO_LARGE: &str = "Modal per satuan jadi terlalu besar. Periksa lagi angkanya.";

pub struct FruitPortion {
    pub product_id: u64,
    pub grams: u32,
}

/// What the scale says of one product, next to the stock the page showed while it was weighed.
pub struct StockCount {
    pub product_id: u64,
    pub recorded: i64,
    pub counted: u32,
}

/// What a stock count did. Products in `recount` changed while being weighed and keep their stock.
#[derive(Default)]
pub struct CountOutcome {
    pub changed: usize,
    pub matched: usize,
    pub recount: Vec<u64>,
}

/// Adds stock bought from `supplier`, and what bringing it in cost. Bought on credit (tempo), its
/// cost becomes a debt to them, the ongkos not, since it went to whoever hauled it.
pub async fn receive(
    user: &User,
    product_id: u64,
    quantity: u32,
    cost: u32,
    transport_cost: u32,
    supplier: &Supplier,
    payment: StockPayment,
) -> laravel::Result<()> {
    if !supplier.is_active {
        invalid!(supplier_id => "Pemasok ini sudah nonaktif. Pilih pemasok lain.");
    }

    db::transaction(async |_| {
        let mut product = lock(product_id).await?;
        let Some(avg_cost) = product.average_cost_after(quantity, i64::from(cost) + i64::from(transport_cost)) else {
            invalid!(cost => COST_TOO_LARGE);
        };
        let stock = product.stock + i64::from(quantity);
        let previous_avg_cost = product.avg_cost;

        update!(product { stock, avg_cost }).await?;
        create!(StockMovement {
            product_id: product.id,
            user_id: user.id,
            kind: MovementKind::Masuk,
            quantity: i64::from(quantity),
            cost: i64::from(cost),
            transport_cost,
            supplier_id: supplier.id,
            supplier_name: &supplier.name,
            on_credit: payment == StockPayment::Tempo,
            previous_avg_cost,
        })
        .await?;

        Ok(())
    })
    .await
}

/// Takes a stock entry back out of stock, and off what the store owes its supplier. A stock entry
/// can only be cancelled once.
pub async fn cancel_entry(user: &User, entry: &StockMovement, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        // Supplier payments hold the settings too, so none can pay off this entry while it's cancelled.
        Settings::hold().await?;
        let entry = StockMovement::query().lock_for_update().find_or_fail(entry.id).await?;
        if entry.cancelled_at.is_some() {
            invalid!(reason => "Stok masuk ini sudah dibatalkan.");
        }
        if entry.returned().await?.quantity > 0 {
            invalid!(reason => "Sebagian stok masuk ini sudah diretur ke pemasok. Batalkan dulu returnya.");
        }
        // Payments aren't for one entry in particular, so owing a supplier less than this entry cost
        // means they paid part of it, and cancelling it would leave the supplier owing the store.
        if !still_owes(&entry, entry.cost).await? {
            invalid!(reason => "Stok masuk ini sudah dibayar. Batalkan dulu pembayarannya di halaman pemasok, lalu minta uangnya kembali.");
        }

        let mut product = lock(entry.product_id).await?;
        let avg_cost = average_cost_without(&entry, &product).await?;
        let stock = product.stock - entry.quantity;

        update!(product { stock, avg_cost }).await?;
        undo(user, entry, MovementKind::BatalMasuk, reason).await
    })
    .await
}

/// Whether the store still owes `entry`'s supplier at least `amount`. Stock that was paid for, or has
/// no supplier, is owed nothing, so nothing taken off it can leave the supplier owing the store.
async fn still_owes(entry: &StockMovement, amount: i64) -> laravel::Result<bool> {
    if !entry.on_credit {
        return Ok(true);
    }
    let Some(supplier_id) = entry.supplier_id else {
        return Ok(true);
    };

    Ok(Supplier::find_or_fail(supplier_id).await?.debt().await? >= amount)
}

/// Gives `quantity` of a stock entry back to its supplier, at the price it was bought for, as if
/// never bought. Bought on credit, its price comes off what the store owes. Paid for, the money
/// comes back into the running drawer when `to_drawer`, or outside it.
pub async fn return_to_supplier(
    user: &User,
    entry: &StockMovement,
    quantity: u32,
    reason: &str,
    to_drawer: Option<bool>,
) -> laravel::Result<StockMovement> {
    db::transaction(async |_| {
        // Supplier payments hold the settings too, so the debt can't change in between.
        Settings::hold().await?;
        let entry = StockMovement::query().lock_for_update().find_or_fail(entry.id).await?;
        if entry.cancelled_at.is_some() {
            invalid!(quantity => "Stok masuk ini sudah dibatalkan.");
        }
        let returned = entry.returned().await?;
        if i64::from(quantity) > entry.quantity - returned.quantity {
            invalid!(quantity => "Lebih dari sisa stok masuk ini yang belum diretur.");
        }
        let cost = entry.price_of_returning(i64::from(quantity), &returned);
        if !still_owes(&entry, cost).await? {
            invalid!(quantity => "Sisa utang ke pemasok ini kurang dari nilai retur, karena stok ini sudah dibayar. Batalkan dulu pembayarannya di halaman pemasok.");
        }
        let shift_id = refund_drawer(&entry, to_drawer).await?;

        let mut product = lock(entry.product_id).await?;
        let previous_avg_cost = product.avg_cost;
        let avg_cost = product.average_cost_after_returning(quantity, cost);
        let stock = product.stock - i64::from(quantity);

        update!(product { stock, avg_cost }).await?;
        create!(StockMovement {
            product_id: product.id,
            user_id: user.id,
            kind: MovementKind::ReturPemasok,
            quantity: -i64::from(quantity),
            cost: -cost,
            supplier_id: entry.supplier_id,
            supplier_name: entry.supplier_name,
            on_credit: entry.on_credit,
            note: reason,
            previous_avg_cost,
            stock_entry_id: entry.id,
            shift_id,
        })
        .await
    })
    .await
}

/// The running shift whose drawer takes the money back, or `None` when it comes off the debt, for
/// stock bought on credit, or when pemilik take it outside the drawer.
async fn refund_drawer(entry: &StockMovement, to_drawer: Option<bool>) -> laravel::Result<Option<u64>> {
    if entry.on_credit {
        return Ok(None);
    }

    match to_drawer {
        None => invalid!(to_drawer => "Pilih uangnya masuk laci atau di luar laci."),
        Some(false) => Ok(None),
        Some(true) => match Shift::running().await? {
            Some(shift) => Ok(Some(shift.id)),
            None => invalid!(to_drawer => "Belum ada shift yang buka, jadi laci belum dipakai. Pilih di luar laci."),
        },
    }
}

/// Puts fruit back that was recorded as returned to its supplier by mistake, with its price back on
/// the debt, or out of the drawer it went into. A return can only be cancelled once.
pub async fn cancel_supplier_return(user: &User, supplier_return: &StockMovement, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        // Stock counts and supplier payments hold the settings too, so neither the stock nor the debt
        // can change in between.
        Settings::hold().await?;
        let supplier_return = StockMovement::query()
            .lock_for_update()
            .find_or_fail(supplier_return.id)
            .await?;
        if supplier_return.cancelled_at.is_some() {
            invalid!(reason => "Retur ini sudah dibatalkan.");
        }
        if counted_since(&supplier_return, &[supplier_return.product_id]).await? {
            invalid!(reason => "Stok produk ini sudah disamakan lewat stok opname sesudah retur ini dicatat, jadi retur ini tidak bisa dibatalkan lagi.");
        }

        let mut product = lock(supplier_return.product_id).await?;
        let avg_cost = average_cost_without(&supplier_return, &product).await?;
        let stock = product.stock - supplier_return.quantity;

        update!(product { stock, avg_cost }).await?;
        undo(user, supplier_return, MovementKind::BatalReturPemasok, reason).await
    })
    .await
}

/// The average cost from before `movement`. Once anything else changed the product's stock after
/// it, the average holds that change too, so it stays as it is.
async fn average_cost_without(movement: &StockMovement, product: &Product) -> laravel::Result<u32> {
    let Some(previous_avg_cost) = movement.previous_avg_cost else {
        return Ok(product.avg_cost);
    };

    let changed_since = StockMovement::query()
        .filter(StockMovement::product_id.eq(movement.product_id))
        .filter(StockMovement::id.gt(movement.id))
        .exists()
        .await?;

    if changed_since {
        return Ok(product.avg_cost);
    }

    Ok(previous_avg_cost)
}

pub async fn discard(user: &User, product_id: u64, quantity: u32, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut product = lock(product_id).await?;
        let cost = product.cost_of(quantity);
        let stock = product.stock - i64::from(quantity);

        update!(product { stock }).await?;
        create!(StockMovement {
            product_id: product.id,
            user_id: user.id,
            kind: MovementKind::Terbuang,
            quantity: -i64::from(quantity),
            cost: -cost,
            note: reason,
        })
        .await?;

        Ok(())
    })
    .await
}

/// Puts fruit recorded as thrown away by mistake back into stock, so it no longer counts against
/// profit. The average cost stays, as the discard left it alone. A discard can only be cancelled once.
pub async fn cancel_discard(user: &User, loss: &StockMovement, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        // Stock counts hold the settings too, so none can weigh this product while its fruit comes back.
        Settings::hold().await?;
        let loss = StockMovement::query().lock_for_update().find_or_fail(loss.id).await?;
        if loss.cancelled_at.is_some() {
            invalid!(reason => "Buah terbuang ini sudah dibatalkan.");
        }
        if counted_since(&loss, &[loss.product_id]).await? {
            invalid!(reason => "Stok produk ini sudah disamakan lewat stok opname sesudah buah terbuang ini dicatat, jadi tidak perlu dibatalkan lagi.");
        }

        let mut product = lock(loss.product_id).await?;
        let stock = product.stock - loss.quantity;

        update!(product { stock }).await?;
        undo(user, loss, MovementKind::BatalTerbuang, reason).await
    })
    .await
}

/// Moves fruit into `count` new pakets. The pakets take the fruit's cost, so the fruit's average
/// cost per kg stays the same. Each fruit's row names the pakets' row, which cancelling the packing
/// starts from.
pub async fn pack(user: &User, paket_id: u64, count: u32, fruits: &[FruitPortion]) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let mut paket = lock(paket_id).await?;
        if paket.sell_by != SellBy::Paket {
            invalid!(product_id => "Pilih produk paket.");
        }

        let mut packed_cost = 0;
        let mut packed_fruit = Vec::with_capacity(fruits.len());
        for (index, portion) in fruits.iter().enumerate() {
            let taken = take_for_packing(user, index, portion).await?;
            packed_cost -= taken.cost;
            packed_fruit.push(taken.id);
        }

        let Some(avg_cost) = paket.average_cost_after(count, packed_cost) else {
            invalid!(quantity => COST_TOO_LARGE);
        };
        let stock = paket.stock + i64::from(count);
        let previous_avg_cost = paket.avg_cost;

        update!(paket { stock, avg_cost }).await?;
        let packing = create!(StockMovement {
            product_id: paket.id,
            user_id: user.id,
            kind: MovementKind::Packing,
            quantity: i64::from(count),
            cost: packed_cost,
            previous_avg_cost,
        })
        .await?;
        update!(StockMovement::query().filter(StockMovement::id.is_in(&packed_fruit)) {
            packing_id: packing.id,
        })
        .await?;

        Ok(())
    })
    .await
}

/// Takes `portion` out of a fruit's stock at its average cost. Its row is minus, as the fruit leaves.
async fn take_for_packing(user: &User, index: usize, portion: &FruitPortion) -> laravel::Result<StockMovement> {
    let mut fruit = lock(portion.product_id).await?;
    if fruit.sell_by != SellBy::Berat {
        invalid!(format!("fruits.{index}.product_id") => "Pilih buah timbang.");
    }

    let cost = fruit.cost_of(portion.grams);
    let stock = fruit.stock - i64::from(portion.grams);

    update!(fruit { stock }).await?;
    create!(StockMovement {
        product_id: fruit.id,
        user_id: user.id,
        kind: MovementKind::Packing,
        quantity: -i64::from(portion.grams),
        cost: -cost,
    })
    .await
}

/// Puts a packing's fruit back, and takes its pakets out again, also those sold or thrown away
/// since. The fruit's average cost stays, as packing left it alone. A packing can only be cancelled
/// once.
pub async fn cancel_packing(user: &User, packing: &StockMovement, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        // Stock counts and packings hold the settings too, so none can change these products meanwhile.
        Settings::hold().await?;
        let packing = StockMovement::query().lock_for_update().find_or_fail(packing.id).await?;
        if packing.cancelled_at.is_some() {
            invalid!(reason => "Packing ini sudah dibatalkan.");
        }
        let fruits = fruit_packed_by(&packing).await?;
        let mut product_ids: Vec<u64> = fruits.iter().map(|fruit| fruit.product_id).collect();
        product_ids.push(packing.product_id);
        if counted_since(&packing, &product_ids).await? {
            invalid!(reason => "Stok paket atau buahnya sudah disamakan lewat stok opname sesudah packing ini dicatat, jadi packing ini tidak bisa dibatalkan lagi.");
        }

        let mut paket = lock(packing.product_id).await?;
        let avg_cost = average_cost_without(&packing, &paket).await?;
        let stock = paket.stock - packing.quantity;

        update!(paket { stock, avg_cost }).await?;
        undo(user, packing, MovementKind::BatalPacking, reason).await?;

        for packed in fruits {
            let mut fruit = lock(packed.product_id).await?;
            let stock = fruit.stock - packed.quantity;

            update!(fruit { stock }).await?;
            undo(user, packed, MovementKind::BatalPacking, reason).await?;
        }

        Ok(())
    })
    .await
}

/// The fruit `packing` took. Packings from before they could be cancelled don't name their fruit,
/// so what to put back is unknown.
async fn fruit_packed_by(packing: &StockMovement) -> laravel::Result<Vec<StockMovement>> {
    let fruits = StockMovement::query()
        .filter(StockMovement::packing_id.eq(packing.id))
        .order_by(StockMovement::id)
        .get()
        .await?;

    if fruits.is_empty() {
        invalid!(reason => "Packing ini dicatat sebelum packing bisa dibatalkan, jadi buah yang dipakai tidak tercatat. Samakan stoknya lewat stok opname.");
    }

    Ok(fruits)
}

/// A stock count of any of `product_ids` after `movement` already set the stock to what was
/// weighed, so undoing `movement` would count it twice.
async fn counted_since(movement: &StockMovement, product_ids: &[u64]) -> laravel::Result<bool> {
    StockMovement::query()
        .filter(StockMovement::product_id.is_in(product_ids))
        .filter(StockMovement::kind.eq(MovementKind::Opname))
        .filter(StockMovement::id.gt(movement.id))
        .exists()
        .await
}

/// Records `kind` to take back what `movement` did to the stock, and marks `movement` cancelled.
async fn undo(user: &User, mut movement: StockMovement, kind: MovementKind, reason: &str) -> laravel::Result<()> {
    create!(StockMovement {
        product_id: movement.product_id,
        user_id: user.id,
        kind,
        quantity: -movement.quantity,
        cost: -movement.cost,
        note: reason,
    })
    .await?;
    update!(movement {
        cancelled_at: laravel::now(),
        cancelled_by: user.id,
        cancel_reason: reason,
    })
    .await?;

    Ok(())
}

/// Sets each product's stock to what was weighed. A product sold or restocked since the page showed
/// its stock is left alone, since the scale may have seen it before or after that change.
pub async fn count(user: &User, counts: &[StockCount]) -> laravel::Result<CountOutcome> {
    db::transaction(async |_| {
        // Sales hold the settings before locking their products, so holding them first keeps a
        // count and a sale from locking each other's products.
        Settings::hold().await?;
        let mut outcome = CountOutcome::default();

        for count in counts {
            let product = lock(count.product_id).await?;
            if product.stock != count.recorded {
                outcome.recount.push(product.id);
                continue;
            }
            if i64::from(count.counted) == product.stock {
                outcome.matched += 1;
                continue;
            }

            record_count(user, product, count.counted).await?;
            outcome.changed += 1;
        }

        Ok(outcome)
    })
    .await
}

/// The difference is valued at the average cost, minus for fruit that went missing and plus for
/// fruit nobody recorded.
async fn record_count(user: &User, mut product: Product, counted: u32) -> laravel::Result<()> {
    let difference = i64::from(counted) - product.stock;
    let Ok(magnitude) = u32::try_from(difference.unsigned_abs()) else {
        invalid!(counts => "Selisihnya terlalu besar. Periksa lagi angkanya.");
    };
    let cost = product.cost_of(magnitude) * difference.signum();

    update!(product {
        stock: i64::from(counted)
    })
    .await?;
    create!(StockMovement {
        product_id: product.id,
        user_id: user.id,
        kind: MovementKind::Opname,
        quantity: difference,
        cost,
    })
    .await?;

    Ok(())
}

/// Reads the product and holds its row until the transaction ends, so two stock changes can't
/// both read the old stock and overwrite each other.
async fn lock(product_id: u64) -> laravel::Result<Product> {
    Product::query().lock_for_update().find_or_fail(product_id).await
}
