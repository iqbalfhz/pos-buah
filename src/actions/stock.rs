use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{MovementKind, Product, SellBy, Settings, StockMovement, User};

const COST_TOO_LARGE: &str = "Modal per satuan jadi terlalu besar. Periksa lagi angkanya.";

pub struct FruitPortion {
    pub product_id: u64,
    pub grams: u32,
}

pub async fn receive(
    user: &User,
    product_id: u64,
    quantity: u32,
    cost: u32,
    supplier_name: &str,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut product = lock(product_id).await?;
        let Some(avg_cost) = product.average_cost_after(quantity, i64::from(cost)) else {
            invalid!(cost => COST_TOO_LARGE);
        };
        let stock = product.stock + i64::from(quantity);

        update!(product { stock, avg_cost }).await?;
        create!(StockMovement {
            product_id: product.id,
            user_id: user.id,
            kind: MovementKind::Masuk,
            quantity: i64::from(quantity),
            cost: i64::from(cost),
            supplier_name,
        })
        .await?;

        Ok(())
    })
    .await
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
