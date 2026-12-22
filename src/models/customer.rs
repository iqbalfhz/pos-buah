use std::collections::HashMap;

use laravel::auth::policy;
use laravel::db;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{DebtPayment, Sale, User};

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

#[derive(db::FromRow)]
struct CustomerTotal {
    customer_id: u64,
    total: i64,
}

impl Customer {
    pub async fn with_debts(customers: Vec<Customer>) -> laravel::Result<Vec<CustomerWithDebt>> {
        let debts = debts(None).await?;

        Ok(customers
            .into_iter()
            .map(|customer| CustomerWithDebt {
                debt: debts.get(&customer.id).copied().unwrap_or(0),
                customer,
            })
            .collect())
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

    /// Bon sales not paid off yet, oldest first. Payments pay off the oldest bon first, since they
    /// aren't made for one bon in particular.
    pub async fn unpaid_bon(&self) -> laravel::Result<Vec<UnpaidBon>> {
        let sales = Sale::query()
            .filter(Sale::customer_id.eq(self.id))
            .filter(Sale::voided_at.is_null())
            .order_by(Sale::created_at)
            .order_by(Sale::id)
            .get()
            .await?;
        let mut paid: i64 = DebtPayment::query()
            .filter(DebtPayment::customer_id.eq(self.id))
            .filter(DebtPayment::cancelled_at.is_null())
            .sum(DebtPayment::amount)
            .await?
            .unwrap_or_default();

        let mut unpaid = Vec::new();
        for sale in sales {
            let covered = paid.min(i64::from(sale.total));
            paid -= covered;
            let remaining = i64::from(sale.total) - covered;
            if remaining > 0 {
                unpaid.push(UnpaidBon {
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
}

/// What customers owe: their bon sales that weren't voided, minus their payments that weren't
/// cancelled. `only` narrows it to one customer.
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

    let mut debts: HashMap<u64, i64> = bon.into_iter().map(|row| (row.customer_id, row.total)).collect();
    for row in paid {
        *debts.entry(row.customer_id).or_default() -= row.total;
    }

    Ok(debts)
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
