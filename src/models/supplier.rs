use std::collections::HashMap;

use laravel::auth::policy;
use laravel::db::{self, Condition};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{MovementKind, Product, Returned, SellBy, StockMovement, SupplierPayment, User, store_days_since};

/// Where the store buys its fruit and pakets, sometimes on credit (tempo).
#[model]
pub struct Supplier {
    pub id: u64,
    pub name: String,
    pub phone: Option<String>,
    pub note: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// What the cashier needs to pick a supplier for a stock entry.
#[derive(Serialize)]
pub struct SupplierOption {
    pub id: u64,
    pub name: String,
}

/// A supplier and what the store owes them right now, for the supplier list.
#[derive(Serialize)]
pub struct SupplierWithDebt {
    #[serde(flatten)]
    pub supplier: Supplier,
    pub debt: i64,
    /// Store days since their oldest unpaid stock entry, or `None` while the store owes them nothing.
    pub debt_days: Option<i64>,
}

/// A stock entry bought on credit.
#[derive(db::FromRow, Serialize)]
pub struct StockInOnCredit {
    pub id: u64,
    pub supplier_id: u64,
    pub product_name: String,
    pub sell_by: SellBy,
    pub quantity: i64,
    pub cost: i64,
    pub created_at: Timestamp,
}

/// A stock entry bought on credit and not paid off yet, with what is left of it.
#[derive(Serialize)]
pub struct UnpaidStockIn {
    #[serde(flatten)]
    pub stock_in: StockInOnCredit,
    pub remaining: i64,
}

#[derive(db::FromRow)]
struct SupplierTotal {
    supplier_id: u64,
    total: i64,
}

#[derive(db::FromRow)]
struct EntryReturns {
    stock_entry_id: u64,
    quantity: i64,
    cost: i64,
}

impl Supplier {
    /// `today` is the store day their debt days count up to.
    pub async fn with_debts(suppliers: Vec<Supplier>, today: Date) -> laravel::Result<Vec<SupplierWithDebt>> {
        let debts = debts(None).await?;
        let mut unpaid = unpaid_stock_in(None).await?;
        let mut with_debts = Vec::new();

        for supplier in suppliers {
            let oldest = unpaid
                .remove(&supplier.id)
                .and_then(|stock_in| stock_in.into_iter().next());
            with_debts.push(SupplierWithDebt {
                debt: debts.get(&supplier.id).copied().unwrap_or(0),
                debt_days: oldest
                    .map(|oldest| store_days_since(oldest.stock_in.created_at, today))
                    .transpose()?,
                supplier,
            });
        }

        Ok(with_debts)
    }

    /// Active suppliers, by name.
    pub async fn options() -> laravel::Result<Vec<SupplierOption>> {
        let suppliers = Supplier::query()
            .filter(Supplier::is_active.eq(true))
            .order_by(Supplier::name)
            .get()
            .await?;

        Ok(suppliers
            .into_iter()
            .map(|supplier| SupplierOption {
                id: supplier.id,
                name: supplier.name,
            })
            .collect())
    }

    pub async fn debt(&self) -> laravel::Result<i64> {
        Ok(debts(Some(self.id)).await?.remove(&self.id).unwrap_or(0))
    }

    pub async fn unpaid_stock_in(&self) -> laravel::Result<Vec<UnpaidStockIn>> {
        Ok(unpaid_stock_in(Some(self.id))
            .await?
            .remove(&self.id)
            .unwrap_or_default())
    }

    /// What is left to pay of every supplier's stock entries on credit, by entry.
    pub async fn unpaid_by_entry() -> laravel::Result<HashMap<u64, i64>> {
        Ok(unpaid_stock_in(None)
            .await?
            .into_values()
            .flatten()
            .map(|unpaid| (unpaid.stock_in.id, unpaid.remaining))
            .collect())
    }
}

/// What the store owes suppliers: stock bought on credit, less what of it went back to them, minus
/// payments that weren't cancelled. `only` narrows it to one supplier.
async fn debts(only: Option<u64>) -> laravel::Result<HashMap<u64, i64>> {
    let bought: Vec<SupplierTotal> = db::table("stock_movements")
        .filter(owed_for_stock())
        .when_some(only, |query, supplier_id| {
            query.filter(StockMovement::supplier_id.eq(supplier_id))
        })
        .select(["stock_movements.supplier_id"])
        .add_select([StockMovement::cost.sum().alias("total")])
        .group_by([StockMovement::supplier_id])
        .get()
        .await?;

    let mut debts: HashMap<u64, i64> = bought.into_iter().map(|row| (row.supplier_id, row.total)).collect();
    for (supplier_id, paid) in payments(only).await? {
        *debts.entry(supplier_id).or_default() -= paid;
    }

    Ok(debts)
}

/// Stock bought on credit, unless the entry was cancelled.
fn bought_on_credit() -> Condition {
    StockMovement::kind.eq(MovementKind::Masuk)
        & StockMovement::on_credit.eq(true)
        & StockMovement::cancelled_at.is_null()
}

/// Stock bought on credit and fruit of it given back to the supplier, unless cancelled. Returns are
/// minus, so together they add up to what the store owes for its stock.
fn owed_for_stock() -> Condition {
    StockMovement::kind.is_in([MovementKind::Masuk, MovementKind::ReturPemasok])
        & StockMovement::on_credit.eq(true)
        & StockMovement::cancelled_at.is_null()
}

/// What the store paid suppliers, leaving out cancelled payments. `only` narrows it to one supplier.
async fn payments(only: Option<u64>) -> laravel::Result<HashMap<u64, i64>> {
    let paid: Vec<SupplierTotal> = db::table("supplier_payments")
        .filter(SupplierPayment::cancelled_at.is_null())
        .when_some(only, |query, supplier_id| {
            query.filter(SupplierPayment::supplier_id.eq(supplier_id))
        })
        .select(["supplier_payments.supplier_id"])
        .add_select([SupplierPayment::amount.sum().alias("total")])
        .group_by([SupplierPayment::supplier_id])
        .get()
        .await?;

    Ok(paid.into_iter().map(|row| (row.supplier_id, row.total)).collect())
}

/// Each supplier's stock entries on credit not paid off yet, oldest first, less what of them went
/// back to the supplier. Payments pay off the oldest entry first, since they aren't made for one
/// entry in particular. `only` narrows it to one supplier.
async fn unpaid_stock_in(only: Option<u64>) -> laravel::Result<HashMap<u64, Vec<UnpaidStockIn>>> {
    let mut bought: Vec<StockInOnCredit> = db::table("stock_movements")
        .join("products", Product::id.eq(StockMovement::product_id))
        .filter(bought_on_credit())
        .when_some(only, |query, supplier_id| {
            query.filter(StockMovement::supplier_id.eq(supplier_id))
        })
        .select([
            "stock_movements.id",
            "stock_movements.supplier_id",
            "products.name as product_name",
            "products.sell_by",
            "stock_movements.quantity",
            "stock_movements.cost",
            "stock_movements.created_at",
        ])
        .order_by(StockMovement::created_at)
        .order_by(StockMovement::id)
        .get()
        .await?;
    let returned = returned_by_entry(only).await?;
    for stock_in in &mut bought {
        if let Some(returned) = returned.get(&stock_in.id) {
            stock_in.quantity -= returned.quantity;
            stock_in.cost -= returned.cost;
        }
    }
    let mut paid = payments(only).await?;
    let mut unpaid: HashMap<u64, Vec<UnpaidStockIn>> = HashMap::new();

    for stock_in in bought {
        let paid_left = paid.entry(stock_in.supplier_id).or_default();
        let covered = (*paid_left).min(stock_in.cost);
        *paid_left -= covered;
        let remaining = stock_in.cost - covered;
        if remaining > 0 {
            unpaid
                .entry(stock_in.supplier_id)
                .or_default()
                .push(UnpaidStockIn { stock_in, remaining });
        }
    }

    Ok(unpaid)
}

/// What of each stock entry went back to its supplier, in returns that weren't cancelled, by entry.
/// `only` narrows it to one supplier.
async fn returned_by_entry(only: Option<u64>) -> laravel::Result<HashMap<u64, Returned>> {
    let returned: Vec<EntryReturns> = db::table("stock_movements")
        .filter(StockMovement::kind.eq(MovementKind::ReturPemasok))
        .filter(StockMovement::cancelled_at.is_null())
        .when_some(only, |query, supplier_id| {
            query.filter(StockMovement::supplier_id.eq(supplier_id))
        })
        .select(["stock_movements.stock_entry_id"])
        .add_select([
            StockMovement::quantity.sum().alias("quantity"),
            StockMovement::cost.sum().alias("cost"),
        ])
        .group_by([StockMovement::stock_entry_id])
        .get()
        .await?;

    Ok(returned
        .into_iter()
        .map(|row| {
            let returned = Returned {
                quantity: -row.quantity,
                cost: -row.cost,
            };
            (row.stock_entry_id, returned)
        })
        .collect())
}

pub struct SupplierPolicy;

#[policy]
impl SupplierPolicy {
    /// What the store owes and pays its suppliers is pemilik's business.
    pub fn manage(user: &User) -> bool {
        user.is_pemilik()
    }
}

#[factory(Supplier)]
pub struct SupplierFactory;

impl SupplierFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Supplier> {
        create!(Supplier {
            name: fake.unique().name(),
        })
    }
}
