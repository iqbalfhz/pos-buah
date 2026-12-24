use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{MovementKind, Product, SellBy, Settings, StockMovement, StockPayment, Supplier, User};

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

/// Adds stock bought from `supplier`. Bought on credit (tempo), its cost becomes a debt to them.
pub async fn receive(
    user: &User,
    product_id: u64,
    quantity: u32,
    cost: u32,
    supplier: &Supplier,
    payment: StockPayment,
) -> laravel::Result<()> {
    if !supplier.is_active {
        invalid!(supplier_id => "Pemasok ini sudah nonaktif. Pilih pemasok lain.");
    }

    db::transaction(async |_| {
        let mut product = lock(product_id).await?;
        let Some(avg_cost) = product.average_cost_after(quantity, i64::from(cost)) else {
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
        let mut entry = StockMovement::query().lock_for_update().find_or_fail(entry.id).await?;
        if entry.cancelled_at.is_some() {
            invalid!(reason => "Stok masuk ini sudah dibatalkan.");
        }
        reject_paid_entry(&entry).await?;

        let mut product = lock(entry.product_id).await?;
        let avg_cost = average_cost_without(&entry, &product).await?;
        let stock = product.stock - entry.quantity;

        update!(product { stock, avg_cost }).await?;
        create!(StockMovement {
            product_id: product.id,
            user_id: user.id,
            kind: MovementKind::BatalMasuk,
            quantity: -entry.quantity,
            cost: -entry.cost,
            note: reason,
        })
        .await?;
        update!(entry {
            cancelled_at: laravel::now(),
            cancelled_by: user.id,
            cancel_reason: reason,
        })
        .await?;

        Ok(())
    })
    .await
}

/// Payments aren't for one entry in particular, so owing a supplier less than this entry cost means
/// they paid part of it, and cancelling it would leave the supplier owing the store.
async fn reject_paid_entry(entry: &StockMovement) -> laravel::Result<()> {
    if !entry.on_credit {
        return Ok(());
    }
    let Some(supplier_id) = entry.supplier_id else {
        return Ok(());
    };

    if Supplier::find_or_fail(supplier_id).await?.debt().await? < entry.cost {
        invalid!(reason => "Stok masuk ini sudah dibayar. Batalkan dulu pembayarannya di halaman pemasok, lalu minta uangnya kembali.");
    }

    Ok(())
}

/// The average cost from before `entry`. Once anything else changed the product's stock after it,
/// the average holds that change too, so it stays as it is.
async fn average_cost_without(entry: &StockMovement, product: &Product) -> laravel::Result<u32> {
    let Some(previous_avg_cost) = entry.previous_avg_cost else {
        return Ok(product.avg_cost);
    };

    let changed_since = StockMovement::query()
        .filter(StockMovement::product_id.eq(entry.product_id))
        .filter(StockMovement::id.gt(entry.id))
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
        let mut loss = StockMovement::query().lock_for_update().find_or_fail(loss.id).await?;
        if loss.cancelled_at.is_some() {
            invalid!(reason => "Buah terbuang ini sudah dibatalkan.");
        }
        reject_counted_since(&loss).await?;

        let mut product = lock(loss.product_id).await?;
        let stock = product.stock - loss.quantity;

        update!(product { stock }).await?;
        create!(StockMovement {
            product_id: product.id,
            user_id: user.id,
            kind: MovementKind::BatalTerbuang,
            quantity: -loss.quantity,
            cost: -loss.cost,
            note: reason,
        })
        .await?;
        update!(loss {
            cancelled_at: laravel::now(),
            cancelled_by: user.id,
            cancel_reason: reason,
        })
        .await?;

        Ok(())
    })
    .await
}

/// A stock count after the discard already set the stock to what was weighed, so putting the fruit
/// back would count it twice.
async fn reject_counted_since(loss: &StockMovement) -> laravel::Result<()> {
    let counted_since = StockMovement::query()
        .filter(StockMovement::product_id.eq(loss.product_id))
        .filter(StockMovement::kind.eq(MovementKind::Opname))
        .filter(StockMovement::id.gt(loss.id))
        .exists()
        .await?;

    if counted_since {
        invalid!(reason => "Stok produk ini sudah disamakan lewat stok opname sesudah buah terbuang ini dicatat, jadi tidak perlu dibatalkan lagi.");
    }

    Ok(())
}

/// Moves fruit into `count` new pakets. The pakets take the fruit's cost, so the fruit's average
/// cost per kg stays the same.
pub async fn pack(user: &User, paket_id: u64, count: u32, fruits: &[FruitPortion]) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let mut paket = lock(paket_id).await?;
        if paket.sell_by != SellBy::Paket {
            invalid!(product_id => "Pilih produk paket.");
        }

        let mut packed_cost = 0;
        for (index, portion) in fruits.iter().enumerate() {
            let mut fruit = lock(portion.product_id).await?;
            if fruit.sell_by != SellBy::Berat {
                invalid!(format!("fruits.{index}.product_id") => "Pilih buah timbang.");
            }

            let cost = fruit.cost_of(portion.grams);
            let stock = fruit.stock - i64::from(portion.grams);
            packed_cost += cost;

            update!(fruit { stock }).await?;
            record_packing(user, &fruit, -i64::from(portion.grams), -cost).await?;
        }

        let Some(avg_cost) = paket.average_cost_after(count, packed_cost) else {
            invalid!(quantity => COST_TOO_LARGE);
        };
        let stock = paket.stock + i64::from(count);

        update!(paket { stock, avg_cost }).await?;
        record_packing(user, &paket, i64::from(count), packed_cost).await?;

        Ok(())
    })
    .await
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

async fn record_packing(user: &User, product: &Product, quantity: i64, cost: i64) -> laravel::Result<()> {
    create!(StockMovement {
        product_id: product.id,
        user_id: user.id,
        kind: MovementKind::Packing,
        quantity,
        cost,
    })
    .await?;

    Ok(())
}
