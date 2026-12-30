//! What was done in the store on a day besides ordinary sales, and who did it.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::iter;

use laravel::auth::policy;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{
    Advance, CashOut, CashOutKind, ChangeLog, ChangeSubject, Customer, DebtPayment, Expense, Markdown, MovementKind,
    Order, PaymentCheck, Payroll, PriceChange, Product, Sale, SaleReturn, Shift, ShiftKind, StockMovement, Supplier,
    SupplierPayment, User, rupiah,
};
use crate::reports::{BankPayment, StoreDays};

/// One thing someone did. Its amount is the money or stock value it moved, without a sign.
#[derive(Serialize)]
pub struct Activity {
    pub at: Timestamp,
    #[serde(skip)]
    user_id: Option<u64>,
    /// Empty for wages paid before the payer was noted.
    pub user: Option<String>,
    pub title: String,
    pub details: Vec<String>,
    pub amount: Option<u64>,
    /// The page it came from.
    pub href: String,
}

impl Activity {
    /// What was done on `date`, the latest first, by everyone or by `user_id` only.
    pub async fn on(date: Date, user_id: Option<u64>) -> laravel::Result<Vec<Activity>> {
        let day = StoreDays::single(date);
        let names: HashMap<u64, String> = User::query()
            .get()
            .await?
            .into_iter()
            .map(|user| (user.id, user.name))
            .collect();

        let mut activities = Vec::new();
        activities.extend(voids(day).await?);
        activities.extend(sale_returns(day).await?);
        activities.extend(orders(day).await?);
        activities.extend(cash_outs(day).await?);
        activities.extend(debt_payments(day).await?);
        activities.extend(payment_checks(day).await?);
        activities.extend(supplier_payments(day).await?);
        activities.extend(stock_movements(day).await?);
        activities.extend(price_changes(day).await?);
        activities.extend(markdowns(day).await?);
        activities.extend(payrolls(day, &names).await?);
        activities.extend(advances(day, &names).await?);
        activities.extend(expenses(day).await?);
        activities.extend(shifts(day).await?);
        activities.extend(change_logs(day).await?);

        // Something done one day may be cancelled on another, so each is kept only on its own day.
        let times = day.times()?;
        activities
            .retain(|activity| times.contains(&activity.at) && user_id.is_none_or(|id| activity.user_id == Some(id)));
        activities.sort_by_key(|activity| Reverse(activity.at));
        for activity in &mut activities {
            activity.user = activity.user_id.and_then(|id| names.get(&id).cloned());
        }

        Ok(activities)
    }

    fn new(at: Timestamp, user_id: impl Into<Option<u64>>, title: String, href: String) -> Activity {
        Activity {
            at,
            user_id: user_id.into(),
            user: None,
            title,
            details: Vec::new(),
            amount: None,
            href,
        }
    }

    fn details(mut self, details: impl IntoIterator<Item = String>) -> Activity {
        self.details.extend(details);
        self
    }

    fn amount(mut self, amount: impl Into<u64>) -> Activity {
        self.amount = Some(amount.into());
        self
    }

    /// This, then its cancellation once there is one, with the reason given.
    fn and_cancellation(self, at: Option<Timestamp>, by: Option<u64>, reason: Option<String>) -> Vec<Activity> {
        let Some(at) = at else {
            return vec![self];
        };

        let cancellation = Activity {
            at,
            user_id: by,
            user: None,
            title: format!("Batal {}", lowercase_first(&self.title)),
            details: reason.into_iter().collect(),
            amount: self.amount,
            href: self.href.clone(),
        };

        vec![self, cancellation]
    }
}

pub struct ActivityPolicy;

#[policy]
impl ActivityPolicy {
    /// The list holds everyone's work, wages and costs, which only pemilik may see.
    pub fn view_any(user: &User) -> bool {
        user.is_pemilik()
    }
}

/// Sales voided on the day. Who voided one, and why, is noted on the stock it put back.
async fn voids(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let sales = Sale::query().filter(day.include(Sale::voided_at)?).get().await?;
    let put_back = StockMovement::query()
        .filter(StockMovement::kind.eq(MovementKind::Batal))
        .filter(StockMovement::sale_id.is_in(sales.iter().map(|sale| sale.id)))
        .get()
        .await?;

    Ok(sales
        .into_iter()
        .filter_map(|sale| {
            let voiding = put_back.iter().find(|movement| movement.sale_id == Some(sale.id));
            let activity = Activity::new(
                sale.voided_at?,
                voiding.map(|movement| movement.user_id),
                format!("Batal struk · {}", sale.number),
                format!("/sales/{}", sale.id),
            );

            Some(
                activity
                    .details(voiding.and_then(|movement| movement.note.clone()))
                    .amount(sale.total),
            )
        })
        .collect())
}

async fn sale_returns(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let returns = SaleReturn::query()
        .filter(day.include(SaleReturn::created_at)?)
        .get()
        .await?;
    let numbers: HashMap<u64, String> = Sale::query()
        .filter(Sale::id.is_in(returns.iter().map(|sale_return| sale_return.sale_id)))
        .get()
        .await?
        .into_iter()
        .map(|sale| (sale.id, sale.number))
        .collect();

    Ok(returns
        .into_iter()
        .map(|sale_return| {
            Activity::new(
                sale_return.created_at,
                sale_return.user_id,
                format!("Retur · {}", numbers[&sale_return.sale_id]),
                format!("/sale-returns/{}", sale_return.id),
            )
            .details([sale_return.reason])
            .amount(sale_return.refund)
        })
        .collect())
}

/// Orders taken, picked up, or cancelled on the day.
async fn orders(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let pickups = Sale::query()
        .filter(Sale::order_id.is_not_null())
        .filter(day.include(Sale::created_at)?)
        .get()
        .await?;
    let orders = Order::query()
        .filter(
            day.include(Order::created_at)?
                | day.include(Order::cancelled_at)?
                | Order::id.is_in(pickups.iter().filter_map(|sale| sale.order_id)),
        )
        .get()
        .await?;
    let names: HashMap<u64, (String, bool)> = orders
        .iter()
        .map(|order| (order.id, (order.customer_name.clone(), order.is_delivery)))
        .collect();

    let picked_up = pickups.into_iter().filter_map(|sale| {
        let order_id = sale.order_id?;
        let (name, is_delivery) = &names[&order_id];
        let handed_over = if *is_delivery { "diantar" } else { "diambil" };
        let activity = Activity::new(
            sale.created_at,
            sale.user_id,
            format!("Pesanan {handed_over} · {name}"),
            format!("/orders/{order_id}"),
        );

        Some(activity.amount(sale.total))
    });
    let taken = orders.into_iter().flat_map(|order| {
        Activity::new(
            order.created_at,
            order.user_id,
            format!("Pesanan · {}", order.customer_name),
            format!("/orders/{}", order.id),
        )
        .details((order.deposit > 0).then(|| format!("DP {}", rupiah(order.deposit))))
        .details(
            order
                .is_delivery
                .then(|| format!("Diantar, ongkir {}", rupiah(order.shipping_fee))),
        )
        .amount(order.total)
        .and_cancellation(order.cancelled_at, order.cancelled_by, order.cancel_reason)
    });

    Ok(picked_up.chain(taken).collect())
}

async fn cash_outs(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let cash_outs = CashOut::query()
        .filter(day.include(CashOut::created_at)? | day.include(CashOut::cancelled_at)?)
        .get()
        .await?;

    Ok(cash_outs
        .into_iter()
        .flat_map(|cash_out| {
            let kind = match cash_out.kind {
                CashOutKind::BiayaToko => "Biaya toko",
                CashOutKind::DiambilPemilik => "Diambil pemilik",
            };

            Activity::new(
                cash_out.created_at,
                cash_out.user_id,
                format!("Kas keluar · {kind}"),
                format!("/cash-outs/{}", cash_out.id),
            )
            .details([cash_out.note])
            .amount(cash_out.amount)
            .and_cancellation(cash_out.cancelled_at, cash_out.cancelled_by, cash_out.cancel_reason)
        })
        .collect())
}

async fn debt_payments(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let payments = DebtPayment::query()
        .filter(day.include(DebtPayment::created_at)? | day.include(DebtPayment::cancelled_at)?)
        .get()
        .await?;
    let customers: HashMap<u64, String> = Customer::query()
        .filter(Customer::id.is_in(payments.iter().map(|payment| payment.customer_id)))
        .get()
        .await?
        .into_iter()
        .map(|customer| (customer.id, customer.name))
        .collect();

    Ok(payments
        .into_iter()
        .flat_map(|payment| {
            Activity::new(
                payment.created_at,
                payment.user_id,
                format!("Bayar bon · {}", customers[&payment.customer_id]),
                format!("/debt-payments/{}", payment.id),
            )
            .amount(payment.amount)
            .and_cancellation(payment.cancelled_at, payment.cancelled_by, payment.cancel_reason)
        })
        .collect())
}

/// Payments pemilik ticked off on the day, or took the tick back from.
async fn payment_checks(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let checks = PaymentCheck::query()
        .filter(day.include(PaymentCheck::created_at)? | day.include(PaymentCheck::unchecked_at)?)
        .get()
        .await?;
    let payments = BankPayment::checked(&checks).await?;

    Ok(checks
        .into_iter()
        .filter_map(|check| {
            let payment = &payments[&check.payment()?];
            let activity = Activity::new(
                check.created_at,
                check.checked_by,
                format!("Cek uang masuk · {}", payment.description),
                payment.href.clone(),
            )
            .amount(payment.amount);

            Some(activity.and_cancellation(check.unchecked_at, check.unchecked_by, None))
        })
        .flatten()
        .collect())
}

async fn supplier_payments(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let payments = SupplierPayment::query()
        .filter(day.include(SupplierPayment::created_at)? | day.include(SupplierPayment::cancelled_at)?)
        .get()
        .await?;
    let suppliers: HashMap<u64, String> = Supplier::query()
        .filter(Supplier::id.is_in(payments.iter().map(|payment| payment.supplier_id)))
        .get()
        .await?
        .into_iter()
        .map(|supplier| (supplier.id, supplier.name))
        .collect();

    Ok(payments
        .into_iter()
        .flat_map(|payment| {
            Activity::new(
                payment.created_at,
                payment.user_id,
                format!("Bayar pemasok · {}", suppliers[&payment.supplier_id]),
                format!("/supplier-payments/{}", payment.id),
            )
            .amount(payment.amount)
            .and_cancellation(payment.cancelled_at, payment.cancelled_by, payment.cancel_reason)
        })
        .collect())
}

/// Stock that came in, was thrown away, packed, counted, or given back to its supplier. A packing is
/// listed by the row its pakets came in on, not the fruit it took.
async fn stock_movements(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let listed_kinds = [
        MovementKind::Masuk,
        MovementKind::Terbuang,
        MovementKind::Opname,
        MovementKind::ReturPemasok,
    ];
    let movements = StockMovement::query()
        .filter(day.include(StockMovement::created_at)? | day.include(StockMovement::cancelled_at)?)
        .filter(
            StockMovement::kind.is_in(listed_kinds)
                | (StockMovement::kind.eq(MovementKind::Packing) & StockMovement::quantity.gt(0)),
        )
        .get()
        .await?;
    let products = products_by_id(movements.iter().map(|movement| movement.product_id)).await?;

    Ok(movements
        .iter()
        .filter_map(|movement| {
            let activity = stock_activity(movement, &products[&movement.product_id])?;

            Some(activity.and_cancellation(
                movement.cancelled_at,
                movement.cancelled_by,
                movement.cancel_reason.clone(),
            ))
        })
        .flatten()
        .collect())
}

fn stock_activity(movement: &StockMovement, product: &Product) -> Option<Activity> {
    let quantity = product.sell_by.describe(movement.quantity.abs());
    let listed = |title: &str, href: String| {
        Activity::new(
            movement.created_at,
            movement.user_id,
            format!("{title} · {}", product.name),
            href,
        )
        .amount(movement.cost.unsigned_abs())
    };

    let activity = match movement.kind {
        MovementKind::Masuk => {
            let credit = if movement.on_credit { ", tempo" } else { "" };
            let transport = match movement.transport_cost {
                0 => String::new(),
                transport_cost => format!(", ongkos {}", rupiah(transport_cost)),
            };
            let detail = format!("{}{credit}{transport}", with_supplier(quantity, "dari", movement));

            listed("Stok masuk", format!("/stock-entries/{}", movement.id)).details([detail])
        }
        MovementKind::Terbuang => listed("Buah terbuang", format!("/stock-losses/{}", movement.id))
            .details([quantity])
            .details(movement.note.clone()),
        MovementKind::Packing => listed("Packing", format!("/packings/{}", movement.id)).details([quantity]),
        MovementKind::Opname => {
            let difference = if movement.quantity < 0 { "Kurang" } else { "Lebih" };

            listed("Stok opname", format!("/products/{}/stock-movements", product.id))
                .details([format!("{difference} {quantity}")])
        }
        MovementKind::ReturPemasok => listed("Retur pemasok", format!("/stock-entries/{}", movement.stock_entry_id?))
            .details([with_supplier(quantity, "ke", movement)])
            .details(movement.note.clone()),
        _ => return None,
    };

    Some(activity)
}

/// Like "12 kg dari CV Segar". Stock older than suppliers has no supplier's name.
fn with_supplier(quantity: String, direction: &str, movement: &StockMovement) -> String {
    match &movement.supplier_name {
        Some(supplier) => format!("{quantity} {direction} {supplier}"),
        None => quantity,
    }
}

/// The price a product was added with is no change, so only later prices are listed.
async fn price_changes(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let changes = PriceChange::query()
        .filter(day.include(PriceChange::created_at)?)
        .filter(PriceChange::previous_price.is_not_null())
        .get()
        .await?;
    let products = products_by_id(changes.iter().map(|change| change.product_id)).await?;

    Ok(changes
        .into_iter()
        .map(|change| {
            Activity::new(
                change.created_at,
                change.user_id,
                format!("Ubah harga · {}", products[&change.product_id].name),
                format!("/products/{}/prices", change.product_id),
            )
            .details(change.changes())
        })
        .collect())
}

/// Obral started, and obral ended before its store day did.
async fn markdowns(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let markdowns = Markdown::query()
        .filter(day.include(Markdown::created_at)?)
        .get()
        .await?;
    let products = products_by_id(markdowns.iter().map(|markdown| markdown.product_id)).await?;
    let href = "/prices/edit";

    Ok(markdowns
        .into_iter()
        .flat_map(|markdown| {
            let name = &products[&markdown.product_id].name;
            let started = Activity::new(
                markdown.created_at,
                markdown.created_by,
                format!("Obral · {name}"),
                href.to_owned(),
            )
            .details([format!("Harga obral {}", rupiah(markdown.price))]);
            let ended = markdown.ended_at.map(|at| {
                Activity::new(
                    at,
                    markdown.ended_by,
                    format!("Obral selesai · {name}"),
                    href.to_owned(),
                )
            });

            iter::once(started).chain(ended)
        })
        .collect())
}

async fn payrolls(day: StoreDays, names: &HashMap<u64, String>) -> laravel::Result<Vec<Activity>> {
    let payrolls = Payroll::query()
        .filter(day.include(Payroll::created_at)? | day.include(Payroll::cancelled_at)?)
        .get()
        .await?;

    Ok(payrolls
        .into_iter()
        .flat_map(|payroll| {
            Activity::new(
                payroll.created_at,
                payroll.paid_by,
                format!("Bayar gaji · {}", names[&payroll.user_id]),
                format!("/payrolls/{}", payroll.id),
            )
            .amount(payroll.total)
            .and_cancellation(payroll.cancelled_at, payroll.cancelled_by, payroll.cancel_reason)
        })
        .collect())
}

async fn advances(day: StoreDays, names: &HashMap<u64, String>) -> laravel::Result<Vec<Activity>> {
    let advances = Advance::query()
        .filter(day.include(Advance::created_at)? | day.include(Advance::cancelled_at)?)
        .get()
        .await?;

    Ok(advances
        .into_iter()
        .flat_map(|advance| {
            Activity::new(
                advance.created_at,
                advance.recorded_by,
                format!("Kasbon · {}", names[&advance.user_id]),
                format!("/users/{}/advances", advance.user_id),
            )
            .details(advance.note)
            .amount(advance.amount)
            .and_cancellation(advance.cancelled_at, advance.cancelled_by, advance.cancel_reason)
        })
        .collect())
}

/// Listed on the day they were noted, which may be after the day they were paid.
async fn expenses(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let expenses = Expense::query()
        .filter(day.include(Expense::created_at)? | day.include(Expense::cancelled_at)?)
        .get()
        .await?;

    Ok(expenses
        .into_iter()
        .flat_map(|expense| {
            Activity::new(
                expense.created_at,
                expense.user_id,
                "Biaya di luar laci".to_owned(),
                format!("/expenses?date={}", expense.paid_on),
            )
            .details([expense.note])
            .amount(expense.amount)
            .and_cancellation(expense.cancelled_at, expense.cancelled_by, expense.cancel_reason)
        })
        .collect())
}

async fn shifts(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let shifts = Shift::query()
        .filter(day.include(Shift::opened_at)? | day.include(Shift::closed_at)?)
        .get()
        .await?;

    Ok(shifts
        .into_iter()
        .flat_map(|shift| {
            let kind = match shift.kind {
                ShiftKind::Reguler => "Reguler",
                ShiftKind::Shift1 => "Shift 1",
                ShiftKind::Shift2 => "Shift 2",
            };
            let href = format!("/shifts/{}", shift.id);
            let opened = Activity::new(
                shift.opened_at,
                shift.user_id,
                format!("Buka shift · {kind}"),
                href.clone(),
            )
            .amount(shift.opening_cash);
            let closed = shift.closed_at.map(|closed_at| match shift.counted_cash {
                Some(counted_cash) => {
                    Activity::new(closed_at, shift.user_id, format!("Tutup shift · {kind}"), href).amount(counted_cash)
                }
                // The next shift opening, or the shift's hours running out, ended it before anyone counted the drawer.
                None => Activity::new(closed_at, shift.user_id, format!("Shift berakhir · {kind}"), href)
                    .details(["Belum dihitung".to_owned()]),
            });

            [Some(opened), closed].into_iter().flatten()
        })
        .collect())
}

async fn change_logs(day: StoreDays) -> laravel::Result<Vec<Activity>> {
    let logs = ChangeLog::query()
        .filter(day.include(ChangeLog::created_at)?)
        .get()
        .await?;

    Ok(logs
        .into_iter()
        .map(|log| {
            let (title, href) = match log.subject {
                ChangeSubject::Pengaturan => ("Ubah pengaturan".to_owned(), "/settings/edit".to_owned()),
                ChangeSubject::Akun => (
                    change_title(&log, "Akun baru", "Ubah akun"),
                    format!("/users/{}/edit", log.subject_id),
                ),
                ChangeSubject::Produk => (
                    change_title(&log, "Produk baru", "Ubah produk"),
                    format!("/products/{}/edit", log.subject_id),
                ),
            };

            Activity::new(log.created_at, log.user_id, title, href).details(log.changes.0)
        })
        .collect())
}

fn change_title(log: &ChangeLog, added: &str, changed: &str) -> String {
    let action = if log.is_new { added } else { changed };

    format!("{action} · {}", log.subject_name)
}

async fn products_by_id(ids: impl IntoIterator<Item = u64>) -> laravel::Result<HashMap<u64, Product>> {
    let products = Product::query().filter(Product::id.is_in(ids)).get().await?;

    Ok(products.into_iter().map(|product| (product.id, product)).collect())
}

/// "Kas keluar" becomes "kas keluar", to follow "Batal".
fn lowercase_first(title: &str) -> String {
    let mut letters = title.chars();
    match letters.next() {
        Some(first) => first.to_lowercase().chain(letters).collect(),
        None => String::new(),
    }
}
