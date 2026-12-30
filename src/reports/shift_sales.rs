//! What one shift's receipts took in, by how they were paid, and what of them was voided or returned
//! since.

use serde::Serialize;

use crate::models::{PaymentMethod, Sale, SaleReturn, Shift};

#[derive(Default, Serialize)]
pub struct ShiftSales {
    transactions: u32,
    /// Money taken for receipts that weren't voided. A pickup takes only what its deposit left.
    cash: i64,
    qris: i64,
    transfer: i64,
    /// Owed by customers instead of paid.
    bon: i64,
    voids: u32,
    voided: i64,
    returns: u32,
    refunded: i64,
}

impl ShiftSales {
    /// Returns count whenever they were made, even after the shift closed.
    pub async fn of(shift: &Shift) -> laravel::Result<ShiftSales> {
        let sales = Sale::query().filter(Sale::shift_id.eq(shift.id)).get().await?;
        let returns = SaleReturn::query()
            .filter(SaleReturn::sale_id.is_in(sales.iter().map(|sale| sale.id)))
            .get()
            .await?;

        let mut totals = ShiftSales::default();
        for sale in &sales {
            match sale.voided_at {
                Some(_) => totals.add_void(sale),
                None => totals.add_sale(sale),
            }
        }
        for sale_return in &returns {
            totals.add_return(sale_return);
        }

        Ok(totals)
    }

    fn add_sale(&mut self, sale: &Sale) {
        self.transactions += 1;
        let cash_part = i64::from(sale.cash_part);
        self.cash += cash_part;
        let received = i64::from(sale.total) - i64::from(sale.deposit) - cash_part;
        match sale.payment_method {
            PaymentMethod::Cash => self.cash += received,
            PaymentMethod::Qris => self.qris += received,
            PaymentMethod::Transfer => self.transfer += received,
            PaymentMethod::Bon => self.bon += received,
        }
    }

    fn add_void(&mut self, sale: &Sale) {
        self.voids += 1;
        self.voided += i64::from(sale.total);
    }

    fn add_return(&mut self, sale_return: &SaleReturn) {
        self.returns += 1;
        self.refunded += i64::from(sale_return.refund);
    }
}
