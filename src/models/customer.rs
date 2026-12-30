use std::cmp::Reverse;
use std::collections::HashMap;

use laravel::auth::policy;
use laravel::db;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{DebtPayment, Sale, SaleItem, SaleReturn, Settings, User, store_days_since};

/// A regular pemilik know well enough to let them pay later (bon).
#[model]
pub struct Customer {
    pub id: u64,
    pub name: String,
    pub phone: Option<String>,
    pub note: Option<String>,
    /// The most this customer may owe. `None` means no limit, and zero means no bon at all.
    pub debt_limit: Option<u32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A customer and what they owe right now, for the customer list.
#[derive(Serialize)]
pub struct CustomerWithDebt {
    #[serde(flatten)]
    pub customer: Customer,
    pub debt: i64,
    /// Store days since their oldest unpaid bon, or `None` while they owe nothing.
    pub debt_days: Option<i64>,
    /// Unpaid for more days than the store's settings allow.
    pub is_overdue: bool,
}

/// What the cashier needs to pick a customer for a bon, without their phone or note.
#[derive(Serialize)]
pub struct BonCustomer {
    pub id: u64,
    pub name: String,
    pub debt: i64,
    pub debt_limit: Option<u32>,
}

/// A bon sale not paid off yet, with what is left of it.
#[derive(Serialize)]
pub struct UnpaidBon {
    pub id: u64,
    pub number: String,
    pub created_at: Timestamp,
    pub total: u32,
    pub remaining: i64,
}

/// An unpaid bon as the faktur prints it: what was bought, and what came off it since.
#[derive(Serialize)]
pub struct InvoiceBon {
    #[serde(flatten)]
    pub bon: UnpaidBon,
    pub items: Vec<SaleItem>,
    /// Taken off by returns.
    pub returned: i64,
    /// Taken off by payments, which pay off the oldest bon first.
    pub paid: i64,
}

#[derive(db::FromRow)]
struct CustomerTotal {
    customer_id: u64,
    total: i64,
}

impl Customer {
    /// `today` is the store day their debt days count up to.
    pub async fn with_debts(customers: Vec<Customer>, today: Date) -> laravel::Result<Vec<CustomerWithDebt>> {
        let debts = debts(None).await?;
        let mut unpaid = unpaid_bon(None).await?;
        let reminder_days = Settings::current().await?.debt_reminder_days;
        let mut with_debts = Vec::new();

        for customer in customers {
            let oldest = unpaid.remove(&customer.id).and_then(|bon| bon.into_iter().next());
            let debt_days = oldest.map(|bon| store_days_since(bon.created_at, today)).transpose()?;
            with_debts.push(CustomerWithDebt {
                debt: debts.get(&customer.id).copied().unwrap_or(0),
                debt_days,
                is_overdue: is_overdue(debt_days, reminder_days),
                customer,
            });
        }

        Ok(with_debts)
    }

    /// Customers whose oldest unpaid bon is older than the store's settings allow, longest unpaid first.
    pub async fn overdue(today: Date) -> laravel::Result<Vec<CustomerWithDebt>> {
        let customers = Customer::query().order_by(Customer::name).get().await?;
        let mut overdue: Vec<CustomerWithDebt> = Customer::with_debts(customers, today)
            .await?
            .into_iter()
            .filter(|customer| customer.is_overdue)
            .collect();
        longest_unpaid_first(&mut overdue);

        Ok(overdue)
    }

    /// Active customers whose limit lets them bon at all.
    pub async fn for_bon() -> laravel::Result<Vec<BonCustomer>> {
        let customers = Customer::query()
            .filter(Customer::is_active.eq(true))
            .order_by(Customer::name)
            .get()
            .await?;
        let debts = debts(None).await?;

        Ok(customers
            .into_iter()
            .filter(|customer| customer.debt_limit != Some(0))
            .map(|customer| BonCustomer {
                id: customer.id,
                debt: debts.get(&customer.id).copied().unwrap_or(0),
                name: customer.name,
                debt_limit: customer.debt_limit,
            })
            .collect())
    }

    pub async fn debt(&self) -> laravel::Result<i64> {
        Ok(debts(Some(self.id)).await?.remove(&self.id).unwrap_or(0))
    }

    pub async fn unpaid_bon(&self) -> laravel::Result<Vec<UnpaidBon>> {
        Ok(unpaid_bon(Some(self.id)).await?.remove(&self.id).unwrap_or_default())
    }

    /// Their unpaid bon, oldest first, item by item.
    pub async fn invoice(&self) -> laravel::Result<Vec<InvoiceBon>> {
        let unpaid = self.unpaid_bon().await?;
        let ids: Vec<u64> = unpaid.iter().map(|bon| bon.id).collect();
        let returned = returned_from(ids.clone()).await?;
        let mut items: HashMap<u64, Vec<SaleItem>> = HashMap::new();
        let sold = SaleItem::query()
            .filter(SaleItem::sale_id.is_in(ids))
            .order_by(SaleItem::id)
            .get()
            .await?;
        for item in sold {
            items.entry(item.sale_id).or_default().push(item);
        }

        Ok(unpaid
            .into_iter()
            .map(|bon| {
                let returned = returned.get(&bon.id).copied().unwrap_or(0);
                InvoiceBon {
                    items: items.remove(&bon.id).unwrap_or_default(),
                    paid: i64::from(bon.total) - returned - bon.remaining,
                    returned,
                    bon,
                }
            })
            .collect())
    }
}

/// Sorts customers by their oldest unpaid bon, keeping the given order among those who owe nothing.
pub fn longest_unpaid_first(customers: &mut [CustomerWithDebt]) {
    customers.sort_by_key(|customer| Reverse(customer.debt_days));
}

/// What customers owe: their bon sales that weren't voided, less what returns took off them, minus
/// their payments that weren't cancelled. `only` narrows it to one customer.
async fn debts(only: Option<u64>) -> laravel::Result<HashMap<u64, i64>> {
    let bon: Vec<CustomerTotal> = db::table("sales")
        .filter(Sale::customer_id.is_not_null())
        .filter(Sale::voided_at.is_null())
        .when_some(only, |query, customer_id| {
            query.filter(Sale::customer_id.eq(customer_id))
        })
        .select(["sales.customer_id"])
        .add_select([Sale::total.sum().alias("total")])
        .group_by([Sale::customer_id])
        .get()
        .await?;

    let mut debts: HashMap<u64, i64> = bon.into_iter().map(|row| (row.customer_id, row.total)).collect();
    for (customer_id, returned) in returned_bon(only).await? {
        *debts.entry(customer_id).or_default() -= returned;
    }
    for (customer_id, paid) in payments(only).await? {
        *debts.entry(customer_id).or_default() -= paid;
    }

    Ok(debts)
}

/// What returns took off customers' bon. A returned sale is never voided. `only` narrows it to one
/// customer.
async fn returned_bon(only: Option<u64>) -> laravel::Result<HashMap<u64, i64>> {
    let returned: Vec<CustomerTotal> = db::table("sale_returns")
        .join("sales", SaleReturn::sale_id.eq(Sale::id))
        .filter(Sale::customer_id.is_not_null())
        .when_some(only, |query, customer_id| {
            query.filter(Sale::customer_id.eq(customer_id))
        })
        .select(["sales.customer_id"])
        .add_select([SaleReturn::refund.sum().alias("total")])
        .group_by([Sale::customer_id])
        .get()
        .await?;

    Ok(returned.into_iter().map(|row| (row.customer_id, row.total)).collect())
}

/// What customers paid off, leaving out cancelled payments. `only` narrows it to one customer.
async fn payments(only: Option<u64>) -> laravel::Result<HashMap<u64, i64>> {
    let paid: Vec<CustomerTotal> = db::table("debt_payments")
        .filter(DebtPayment::cancelled_at.is_null())
        .when_some(only, |query, customer_id| {
            query.filter(DebtPayment::customer_id.eq(customer_id))
        })
        .select(["debt_payments.customer_id"])
        .add_select([DebtPayment::amount.sum().alias("total")])
        .group_by([DebtPayment::customer_id])
        .get()
        .await?;

    Ok(paid.into_iter().map(|row| (row.customer_id, row.total)).collect())
}

/// Each customer's bon sales not paid off yet, oldest first. Payments pay off the oldest bon first,
/// since they aren't made for one bon in particular. `only` narrows it to one customer.
async fn unpaid_bon(only: Option<u64>) -> laravel::Result<HashMap<u64, Vec<UnpaidBon>>> {
    let sales = Sale::query()
        .filter(Sale::customer_id.is_not_null())
        .filter(Sale::voided_at.is_null())
        .when_some(only, |query, customer_id| {
            query.filter(Sale::customer_id.eq(customer_id))
        })
        .order_by(Sale::created_at)
        .order_by(Sale::id)
        .get()
        .await?;
    let returned = returned_from(sales.iter().map(|sale| sale.id).collect()).await?;
    let mut paid = payments(only).await?;
    let mut unpaid: HashMap<u64, Vec<UnpaidBon>> = HashMap::new();

    for sale in sales {
        let Some(customer_id) = sale.customer_id else {
            continue;
        };
        let owed = i64::from(sale.total) - returned.get(&sale.id).copied().unwrap_or(0);
        let paid_left = paid.entry(customer_id).or_default();
        let covered = (*paid_left).min(owed);
        *paid_left -= covered;
        let remaining = owed - covered;
        if remaining > 0 {
            unpaid.entry(customer_id).or_default().push(UnpaidBon {
                id: sale.id,
                number: sale.number,
                created_at: sale.created_at,
                total: sale.total,
                remaining,
            });
        }
    }

    Ok(unpaid)
}

/// What returns took off each of these sales, by sale.
async fn returned_from(sale_ids: Vec<u64>) -> laravel::Result<HashMap<u64, i64>> {
    let returns = SaleReturn::query()
        .filter(SaleReturn::sale_id.is_in(sale_ids))
        .get()
        .await?;
    let mut returned: HashMap<u64, i64> = HashMap::new();

    for sale_return in &returns {
        *returned.entry(sale_return.sale_id).or_default() += i64::from(sale_return.refund);
    }

    Ok(returned)
}

/// Bon unpaid for more days than `reminder_days`. Without a setting, nothing is overdue.
fn is_overdue(debt_days: Option<i64>, reminder_days: Option<u32>) -> bool {
    match (debt_days, reminder_days) {
        (Some(days), Some(limit)) => days > i64::from(limit),
        _ => false,
    }
}

pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_pemilik()
    }
}

#[factory(Customer)]
pub struct CustomerFactory;

impl CustomerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
        create!(Customer {
            name: fake.unique().name(),
        })
    }
}
