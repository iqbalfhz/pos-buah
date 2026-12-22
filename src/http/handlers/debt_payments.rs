pub mod cancellations;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions;
use crate::models::{Customer, DebtPayment, DebtPaymentPolicy, PaymentMethod, Settings, Shift, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewDebtPayment {
    #[validate(required, exists(Customer::id))]
    customer_id: u64,
    #[validate(required, min_value(1).message("Isi jumlah yang dibayar."))]
    amount: u32,
    #[validate(
        required,
        one_of([PaymentMethod::Cash, PaymentMethod::Qris, PaymentMethod::Transfer])
            .message("Pilih tunai, QRIS, atau transfer.")
    )]
    payment_method: PaymentMethod,
}

/// Who cancelled a payment and why.
#[derive(Serialize)]
struct Cancelling {
    by: String,
    reason: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewDebtPayment>,
) -> laravel::Result<Redirect> {
    let customer = Customer::find_or_fail(input.customer_id).await?;
    let shift = Shift::open_for(&user).await?;

    let payment =
        actions::debt_payments::record(&user, shift.as_ref(), &customer, input.amount, input.payment_method).await?;

    // Only a fresh payment opens the print dialog; reopening its receipt later doesn't.
    inertia::flash("print", true)?;

    Ok(redirect!(show, &payment))
}

/// The payment's receipt. The customer page already shows every payment to every cashier, so any
/// cashier may reprint one.
pub async fn show(user: Authenticated<User>, debt_payment: DebtPayment) -> laravel::Result<Page> {
    let customer = Customer::find_or_fail(debt_payment.customer_id).await?;
    let cashier = User::find_or_fail(debt_payment.user_id).await?.name;
    let cancelling = cancelling_of(&debt_payment).await?;
    let can_cancel = debt_payment.cancelled_at.is_none() && user.can(DebtPaymentPolicy::cancel, &debt_payment).await?;

    Ok(inertia::render(
        "DebtPayments/Show",
        props! {
            payment => debt_payment,
            customer_id => customer.id,
            customer => customer.name,
            cashier,
            cancelling,
            can_cancel,
            settings => Settings::current().await?,
        },
    ))
}

async fn cancelling_of(payment: &DebtPayment) -> laravel::Result<Option<Cancelling>> {
    let Some(cancelled_by) = payment.cancelled_by else {
        return Ok(None);
    };

    Ok(Some(Cancelling {
        by: User::find_or_fail(cancelled_by).await?.name,
        reason: payment.cancel_reason.clone(),
    }))
}
