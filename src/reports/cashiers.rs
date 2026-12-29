//! What each person sold during a report's days, and what their drawers came up short or over.

use std::collections::HashMap;

use serde::Serialize;

use super::{Refund, ShiftSummary, StoreDays, ValidSale};
use crate::models::{Sale, User};

/// One person's sales. Voided sales and returns count against whoever made the sale, whoever undid it.
#[derive(Default, Serialize)]
pub struct CashierSales {
    user_id: u64,
    name: String,
    transactions: u32,
    /// Already less the returns, so the rows add up to the report's sales.
    sales: i64,
    voids: u32,
    voided: i64,
    returns: u32,
    refunded: i64,
    cash_short: i64,
    cash_over: i64,
    uncounted_shifts: u32,
}

impl CashierSales {
    /// Everyone who sold or opened a shift during `days`, biggest sales first. `sales` and `shifts` are
    /// the report's own, which the caller already has.
    pub async fn during(
        days: StoreDays,
        sales: &[ValidSale],
        shifts: &[ShiftSummary],
    ) -> laravel::Result<Vec<CashierSales>> {
        let mut cashiers: HashMap<u64, CashierSales> = HashMap::new();

        for sale in sales {
            cashiers.entry(sale.user_id).or_default().add_sale(sale);
        }
        for refund in &Refund::during(days, None).await? {
            cashiers.entry(refund.sold_by).or_default().add_return(refund);
        }
        for voided in &voided_during(days).await? {
            cashiers.entry(voided.user_id).or_default().add_void(voided);
        }
        for summary in shifts {
            cashiers.entry(summary.shift.user_id).or_default().add_shift(summary);
        }

        named(cashiers).await
    }

    fn add_sale(&mut self, sale: &ValidSale) {
        self.transactions += 1;
        self.sales += i64::from(sale.total);
    }

    fn add_return(&mut self, refund: &Refund) {
        self.returns += 1;
        self.refunded += i64::from(refund.refund);
        self.sales -= i64::from(refund.refund);
    }

    fn add_void(&mut self, sale: &Sale) {
        self.voids += 1;
        self.voided += i64::from(sale.total);
    }

    fn add_shift(&mut self, summary: &ShiftSummary) {
        match summary.cash_difference {
            Some(difference) if difference < 0 => self.cash_short += difference.abs(),
            Some(difference) => self.cash_over += difference,
            None => {}
        }
        if summary.is_uncounted {
            self.uncounted_shifts += 1;
        }
    }
}

/// Sales made during `days` that were voided later.
async fn voided_during(days: StoreDays) -> laravel::Result<Vec<Sale>> {
    Sale::query()
        .filter(Sale::voided_at.is_not_null())
        .filter(days.include(Sale::created_at)?)
        .get()
        .await
}

async fn named(cashiers: HashMap<u64, CashierSales>) -> laravel::Result<Vec<CashierSales>> {
    let users = User::query()
        .filter(User::id.is_in(cashiers.keys().copied()))
        .get()
        .await?;
    let names: HashMap<u64, String> = users.into_iter().map(|user| (user.id, user.name)).collect();
    let mut rows: Vec<CashierSales> = cashiers
        .into_iter()
        .map(|(user_id, row)| CashierSales {
            user_id,
            name: names[&user_id].clone(),
            ..row
        })
        .collect();
    rows.sort_by(|first, second| {
        second
            .sales
            .cmp(&first.sales)
            .then_with(|| first.name.cmp(&second.name))
    });

    Ok(rows)
}
