//! A report's days and receipts as rows of a spreadsheet, written as CSV for any program or as an
//! Excel workbook.

use std::collections::{BTreeMap, HashMap};

use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use rust_xlsxwriter::utility::cell_range;
use rust_xlsxwriter::{Format, Formula, Workbook, Worksheet};

use super::{Earnings, StoreDays, SupplierPurchases, ValidSale, earnings_by_day, store_date};
use crate::models::{
    Customer, Expense, Order, PaymentMethod, Payroll, STORE_TIMEZONE, Sale, SaleItem, SaleReturn, User,
};

/// Tells Excel the file is UTF-8, so names keep their letters.
const BYTE_ORDER_MARK: &str = "\u{feff}";
/// What Excel set to Indonesian splits columns on, since its decimals take the comma.
const DELIMITER: &str = ";";
const LINE_END: &str = "\r\n";
/// Excel runs a cell that starts with one of these as a formula.
const FORMULA_STARTS: [char; 6] = ['=', '+', '-', '@', '\t', '\r'];
const RUPIAH_FORMAT: &str = "#,##0";
const TIME_FORMAT: &str = "%Y-%m-%d %H:%M";
const ITEM_SEPARATOR: &str = "; ";
const MONTH_FORMAT: &str = "%Y-%m";
const NO_SUPPLIER: &str = "Tanpa pemasok";

/// After the day or the month each row adds up.
const FIGURE_HEADERS: [&str; 14] = [
    "Transaksi",
    "Penjualan",
    "Retur",
    "Pajak",
    "Modal",
    "Terbuang",
    "Selisih stok opname",
    "Biaya toko",
    "DP hangus",
    "Ongkir",
    "Laba",
    "Gaji dibayar",
    "Biaya di luar laci",
    "Laba bersih",
];
const SALE_HEADERS: [&str; 13] = [
    "Nomor struk",
    "Waktu",
    "Kasir",
    "Cara bayar",
    "Pelanggan",
    "Barang",
    "Diskon",
    "Pajak",
    "DP",
    "Ongkir",
    "Total",
    "Retur",
    "Status",
];
const SUPPLIER_HEADERS: [&str; 6] = ["Pemasok", "Stok masuk", "Dibeli", "Retur", "Bersih", "Belum lunas"];

pub enum Cell {
    Text(String),
    Number(i64),
}

pub struct Sheet {
    name: &'static str,
    headers: Vec<&'static str>,
    rows: Vec<Vec<Cell>>,
    /// Whether Excel adds up its numbers in a last row.
    has_total: bool,
}

impl Sheet {
    /// Every day of `days`, quiet ones too, with the profit's breakdown as Rincian laba shows it, then
    /// the wages and the costs outside the drawer paid that day.
    pub async fn days(days: StoreDays) -> laravel::Result<Sheet> {
        let figures = Figures::by_day(days).await?;

        let mut rows = Vec::new();
        let mut date = days.first;
        while date <= days.last {
            rows.push(figures.row(date.to_string(), date));
            date = date.tomorrow()?;
        }

        Ok(Sheet {
            name: "Per hari",
            headers: figure_headers("Tanggal"),
            rows,
            has_total: true,
        })
    }

    /// Every month of `days`, quiet ones too, adding up its days like `days` lists them.
    pub async fn months(days: StoreDays) -> laravel::Result<Sheet> {
        let figures = Figures::by_day(days).await?.by_month();

        let mut rows = Vec::new();
        let mut month = days.first.first_of_month();
        while month <= days.last {
            rows.push(figures.row(month.strftime(MONTH_FORMAT).to_string(), month));
            month = month.checked_add(1.month())?;
        }

        Ok(Sheet {
            name: "Per bulan",
            headers: figure_headers("Bulan"),
            rows,
            has_total: true,
        })
    }

    /// What was bought from each supplier during `days`, as Laporan shows it.
    pub async fn suppliers(days: StoreDays) -> laravel::Result<Sheet> {
        let rows = SupplierPurchases::during(days)
            .await?
            .iter()
            .map(supplier_row)
            .collect();

        Ok(Sheet {
            name: "Pemasok",
            headers: SUPPLIER_HEADERS.to_vec(),
            rows,
            has_total: true,
        })
    }

    /// Every receipt of `days`, the oldest first, voided ones marked.
    pub async fn sales(days: StoreDays) -> laravel::Result<Sheet> {
        let sales = Sale::query()
            .filter(days.include(Sale::created_at)?)
            .order_by(Sale::created_at)
            .order_by(Sale::id)
            .get()
            .await?;
        let details = SaleDetails::of(&sales).await?;
        let rows = sales
            .iter()
            .map(|sale| details.row(sale))
            .collect::<laravel::Result<_>>()?;

        Ok(Sheet {
            name: "Per transaksi",
            headers: SALE_HEADERS.to_vec(),
            rows,
            has_total: false,
        })
    }

    pub fn to_csv(&self) -> String {
        let mut csv = String::from(BYTE_ORDER_MARK);
        push_line(&mut csv, self.headers.iter().map(|header| csv_text(header)));
        for row in &self.rows {
            push_line(&mut csv, row.iter().map(csv_field));
        }

        csv
    }

    fn write_to(&self, worksheet: &mut Worksheet, formats: &Formats) -> laravel::Result<()> {
        worksheet.set_name(self.name)?;
        for (column, header) in (0..).zip(&self.headers) {
            worksheet.write_string_with_format(0, column, *header, &formats.header)?;
        }
        worksheet.set_freeze_panes(1, 0)?;

        for (row, cells) in (1..).zip(&self.rows) {
            for (column, cell) in (0..).zip(cells) {
                match cell {
                    Cell::Text(text) => worksheet.write_string(row, column, text)?,
                    Cell::Number(number) => {
                        worksheet.write_number_with_format(row, column, as_excel(*number), &formats.rupiah)?
                    }
                };
            }
        }
        // Nothing to add up in a sheet without rows, like a month nothing was bought.
        if self.has_total && !self.rows.is_empty() {
            self.write_total(worksheet, formats)?;
        }
        worksheet.autofit();

        Ok(())
    }

    /// Sums Excel keeps up to date if the rows above change, with their values for viewers that don't count.
    fn write_total(&self, worksheet: &mut Worksheet, formats: &Formats) -> laravel::Result<()> {
        let last_row = u32::try_from(self.rows.len())?;
        let total_row = last_row + 1;
        worksheet.write_string_with_format(total_row, 0, "Total", &formats.header)?;

        for column in 1..u16::try_from(self.headers.len())? {
            let sum: i64 = self
                .rows
                .iter()
                .filter_map(|cells| match cells.get(usize::from(column)) {
                    Some(Cell::Number(number)) => Some(*number),
                    _ => None,
                })
                .sum();
            let formula =
                Formula::new(format!("=SUM({})", cell_range(1, column, last_row, column))).set_result(sum.to_string());
            worksheet.write_formula_with_format(total_row, column, formula, &formats.total)?;
        }

        Ok(())
    }
}

/// One Excel file holding `sheets`, each on its own tab.
pub fn workbook(sheets: &[Sheet]) -> laravel::Result<Vec<u8>> {
    let mut workbook = Workbook::new();
    let formats = Formats::new();
    for sheet in sheets {
        sheet.write_to(workbook.add_worksheet(), &formats)?;
    }

    Ok(workbook.save_to_buffer()?)
}

/// Like "laporan-per-hari-2026-12-01-2026-12-31.csv", or with one date for a single day.
pub fn file_name(prefix: &str, days: StoreDays, extension: &str) -> String {
    if days.first == days.last {
        return format!("{prefix}-{}.{extension}", days.first);
    }

    format!("{prefix}-{}-{}.{extension}", days.first, days.last)
}

struct Formats {
    header: Format,
    rupiah: Format,
    total: Format,
}

impl Formats {
    fn new() -> Formats {
        Formats {
            header: Format::new().set_bold(),
            rupiah: Format::new().set_num_format(RUPIAH_FORMAT),
            total: Format::new().set_bold().set_num_format(RUPIAH_FORMAT),
        }
    }
}

/// The day or the month a row adds up, then the figures.
fn figure_headers(first: &'static str) -> Vec<&'static str> {
    [first].into_iter().chain(FIGURE_HEADERS).collect()
}

/// A report's earnings and what left the store's money outside the profit, by day or by month.
struct Figures {
    earnings: BTreeMap<Date, Earnings>,
    wages: HashMap<Date, i64>,
    expenses: HashMap<Date, i64>,
}

impl Figures {
    async fn by_day(days: StoreDays) -> laravel::Result<Figures> {
        let sales = ValidSale::during(days, None).await?;

        Ok(Figures {
            earnings: earnings_by_day(days, &sales).await?,
            wages: wages_by_day(days).await?,
            expenses: expenses_by_day(days).await?,
        })
    }

    /// Each month under its first day.
    fn by_month(self) -> Figures {
        Figures {
            earnings: Earnings::by_month(&self.earnings),
            wages: sum_by_month(&self.wages),
            expenses: sum_by_month(&self.expenses),
        }
    }

    /// The row of `date`, a quiet one when nothing happened then.
    fn row(&self, label: String, date: Date) -> Vec<Cell> {
        let quiet = Earnings::default();
        let paid = Paid {
            wages: self.wages.get(&date).copied().unwrap_or(0),
            expenses: self.expenses.get(&date).copied().unwrap_or(0),
        };

        figure_row(label, self.earnings.get(&date).unwrap_or(&quiet), &paid)
    }
}

fn sum_by_month(by_day: &HashMap<Date, i64>) -> HashMap<Date, i64> {
    let mut by_month = HashMap::new();
    for (date, amount) in by_day {
        *by_month.entry(date.first_of_month()).or_default() += amount;
    }

    by_month
}

/// What left the store's money outside the profit.
struct Paid {
    wages: i64,
    expenses: i64,
}

fn figure_row(label: String, earnings: &Earnings, paid: &Paid) -> Vec<Cell> {
    vec![
        Cell::Text(label),
        Cell::Number(i64::from(earnings.transactions)),
        Cell::Number(earnings.sales + earnings.returns),
        Cell::Number(earnings.returns),
        Cell::Number(earnings.tax),
        Cell::Number(earnings.cost),
        Cell::Number(earnings.discarded),
        Cell::Number(earnings.stock_difference),
        Cell::Number(earnings.store_costs),
        Cell::Number(earnings.forfeited_deposits),
        Cell::Number(earnings.shipping_fees),
        Cell::Number(earnings.profit),
        Cell::Number(paid.wages),
        Cell::Number(paid.expenses),
        Cell::Number(earnings.profit - paid.wages - paid.expenses),
    ]
}

fn supplier_row(purchases: &SupplierPurchases) -> Vec<Cell> {
    let supplier = purchases.supplier_name.as_deref().unwrap_or(NO_SUPPLIER);

    vec![
        Cell::Text(supplier.to_owned()),
        Cell::Number(i64::from(purchases.entries)),
        Cell::Number(purchases.bought),
        Cell::Number(purchases.returned),
        Cell::Number(purchases.net),
        Cell::Number(purchases.unpaid),
    ]
}

async fn wages_by_day(days: StoreDays) -> laravel::Result<HashMap<Date, i64>> {
    let payrolls = Payroll::query()
        .filter(days.include(Payroll::created_at)?)
        .filter(Payroll::cancelled_at.is_null())
        .get()
        .await?;

    let mut paid = HashMap::new();
    for payroll in payrolls {
        *paid.entry(store_date(payroll.created_at)?).or_default() += payroll.wages();
    }

    Ok(paid)
}

async fn expenses_by_day(days: StoreDays) -> laravel::Result<HashMap<Date, i64>> {
    let expenses = Expense::query()
        .filter(days.include_day(Expense::paid_on))
        .filter(Expense::cancelled_at.is_null())
        .get()
        .await?;

    let mut paid = HashMap::new();
    for expense in expenses {
        *paid.entry(expense.paid_on).or_default() += i64::from(expense.amount);
    }

    Ok(paid)
}

/// What a receipt's row names besides the sale itself, looked up once for all of them.
struct SaleDetails {
    cashiers: HashMap<u64, String>,
    customers: HashMap<u64, String>,
    /// Who ordered what a sale picked up.
    orderers: HashMap<u64, String>,
    items: HashMap<u64, Vec<SaleItem>>,
    refunds: HashMap<u64, i64>,
}

impl SaleDetails {
    async fn of(sales: &[Sale]) -> laravel::Result<SaleDetails> {
        let ids: Vec<u64> = sales.iter().map(|sale| sale.id).collect();
        let cashier_ids: Vec<u64> = sales.iter().map(|sale| sale.user_id).collect();
        let customer_ids: Vec<u64> = sales.iter().filter_map(|sale| sale.customer_id).collect();
        let order_ids: Vec<u64> = sales.iter().filter_map(|sale| sale.order_id).collect();

        let cashiers = User::query().filter(User::id.is_in(cashier_ids)).get().await?;
        let customers = Customer::query().filter(Customer::id.is_in(customer_ids)).get().await?;
        let orders = Order::query().filter(Order::id.is_in(order_ids)).get().await?;
        let items = SaleItem::query()
            .filter(SaleItem::sale_id.is_in(ids.clone()))
            .order_by(SaleItem::id)
            .get()
            .await?;
        let returns = SaleReturn::query().filter(SaleReturn::sale_id.is_in(ids)).get().await?;

        let mut items_by_sale: HashMap<u64, Vec<SaleItem>> = HashMap::new();
        for item in items {
            items_by_sale.entry(item.sale_id).or_default().push(item);
        }
        let mut refunds = HashMap::new();
        for sale_return in returns {
            *refunds.entry(sale_return.sale_id).or_default() += i64::from(sale_return.refund);
        }

        Ok(SaleDetails {
            cashiers: cashiers.into_iter().map(|user| (user.id, user.name)).collect(),
            customers: customers
                .into_iter()
                .map(|customer| (customer.id, customer.name))
                .collect(),
            orderers: orders
                .into_iter()
                .map(|order| (order.id, order.customer_name))
                .collect(),
            items: items_by_sale,
            refunds,
        })
    }

    fn row(&self, sale: &Sale) -> laravel::Result<Vec<Cell>> {
        let items = self.items.get(&sale.id).map(Vec::as_slice).unwrap_or_default();
        let discount: i64 = items
            .iter()
            .map(|item| i64::from(item.discount) + i64::from(item.cart_discount))
            .sum();

        Ok(vec![
            Cell::Text(sale.number.clone()),
            Cell::Text(sale.created_at.in_tz(STORE_TIMEZONE)?.format(TIME_FORMAT)),
            Cell::Text(self.cashiers.get(&sale.user_id).cloned().unwrap_or_default()),
            Cell::Text(payment_of(sale)),
            Cell::Text(self.customer_of(sale)),
            Cell::Text(describe_items(items)),
            Cell::Number(discount),
            Cell::Number(i64::from(sale.tax)),
            Cell::Number(i64::from(sale.deposit)),
            Cell::Number(i64::from(sale.shipping_fee)),
            Cell::Number(i64::from(sale.total)),
            Cell::Number(self.refunds.get(&sale.id).copied().unwrap_or(0)),
            Cell::Text(status_of(sale).to_owned()),
        ])
    }

    /// The bon customer, or whoever ordered what the sale picked up. Only the name.
    fn customer_of(&self, sale: &Sale) -> String {
        let customer = sale.customer_id.and_then(|id| self.customers.get(&id));
        let orderer = sale.order_id.and_then(|id| self.orderers.get(&id));

        customer.or(orderer).cloned().unwrap_or_default()
    }
}

/// A split payment names both parts, like "Tunai 5000 + QRIS 14500".
fn payment_of(sale: &Sale) -> String {
    let method = payment_label(sale.payment_method);
    if sale.cash_part == 0 {
        return method.to_owned();
    }

    let cash = payment_label(PaymentMethod::Cash);
    let rest = sale.total - sale.cash_part;
    format!("{cash} {} + {method} {rest}", sale.cash_part)
}

fn payment_label(method: PaymentMethod) -> &'static str {
    match method {
        PaymentMethod::Cash => "Tunai",
        PaymentMethod::Qris => "QRIS",
        PaymentMethod::Transfer => "Transfer",
        PaymentMethod::Bon => "Bon",
    }
}

fn status_of(sale: &Sale) -> &'static str {
    match sale.voided_at {
        Some(_) => "Dibatalkan",
        None => "Sah",
    }
}

/// Like "Jeruk Medan 1,2 kg; Parsel Besar 1 paket".
fn describe_items(items: &[SaleItem]) -> String {
    items
        .iter()
        .map(|item| {
            format!(
                "{} {}",
                item.product_name,
                item.sell_by.describe(i64::from(item.quantity))
            )
        })
        .collect::<Vec<_>>()
        .join(ITEM_SEPARATOR)
}

/// Rupiah stay far below 2^53, so Excel's floating point holds them exactly.
fn as_excel(number: i64) -> f64 {
    number as f64
}

fn push_line(csv: &mut String, fields: impl Iterator<Item = String>) {
    csv.push_str(&fields.collect::<Vec<_>>().join(DELIMITER));
    csv.push_str(LINE_END);
}

fn csv_field(cell: &Cell) -> String {
    match cell {
        Cell::Text(text) => csv_text(text),
        Cell::Number(number) => number.to_string(),
    }
}

/// Text Excel would run as a formula starts with an apostrophe, so it stays text. Text holding the
/// delimiter, a quote, or a line break is quoted.
fn csv_text(text: &str) -> String {
    let text = match text.starts_with(FORMULA_STARTS) {
        true => format!("'{text}"),
        false => text.to_owned(),
    };
    if !text.contains(DELIMITER) && !text.contains(['"', '\n', '\r']) {
        return text;
    }

    format!("\"{}\"", text.replace('"', "\"\""))
}
