pub mod cancellations;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions;
use crate::http::handlers::{Cancelling, suppliers};
use crate::models::{Shift, Supplier, SupplierPayment, SupplierPolicy, User};

#[laravel::input]
#[validate(authorize(SupplierPolicy::manage))]
pub struct NewSupplierPayment {
    #[validate(required, exists(Supplier::id))]
    supplier_id: u64,
    #[validate(required, min_value(1).message("Isi jumlah yang dibayar."))]
    amount: u32,
    #[validate(required.message("Pilih dari laci atau di luar laci."))]
    from_drawer: bool,
}

/// The shift whose drawer paid, and who ran it.
#[derive(Serialize)]
struct PaidFromDrawer {
    shift: Shift,
    cashier: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewSupplierPayment>,
) -> laravel::Result<Redirect> {
    let supplier = Supplier::find_or_fail(input.supplier_id).await?;
    let shift = if input.from_drawer {
        Some(running_drawer().await?)
    } else {
        None
    };

    actions::supplier_payments::record(&user, shift.as_ref(), &supplier, input.amount).await?;

    Ok(redirect!(suppliers::show, &supplier).with("status", "Pembayaran ke pemasok dicatat."))
}

pub async fn show(user: Authenticated<User>, supplier_payment: SupplierPayment) -> laravel::Result<Page> {
    user.authorize(SupplierPolicy::manage, ()).await?;

    let supplier = Supplier::find_or_fail(supplier_payment.supplier_id).await?;
    let paid_by = User::find_or_fail(supplier_payment.user_id).await?.name;
    let drawer = match supplier_payment.shift_id {
        Some(shift_id) => Some(PaidFromDrawer::of(shift_id).await?),
        None => None,
    };
    let cancelling = Cancelling::of(supplier_payment.cancelled_by, supplier_payment.cancel_reason.as_deref()).await?;

    Ok(inertia::render(
        "SupplierPayments/Show",
        props! {
            payment => supplier_payment,
            supplier_id => supplier.id,
            supplier => supplier.name,
            paid_by,
            drawer,
            cancelling,
        },
    ))
}

impl PaidFromDrawer {
    async fn of(shift_id: u64) -> laravel::Result<PaidFromDrawer> {
        let shift = Shift::find_or_fail(shift_id).await?;
        let cashier = User::find_or_fail(shift.user_id).await?.name;

        Ok(PaidFromDrawer { shift, cashier })
    }
}

async fn running_drawer() -> laravel::Result<Shift> {
    let Some(shift) = Shift::running().await? else {
        invalid!(from_drawer => "Belum ada shift yang buka, jadi laci belum dipakai. Pilih di luar laci.");
    };

    Ok(shift)
}
