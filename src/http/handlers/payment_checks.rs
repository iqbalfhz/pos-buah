use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions;
use crate::models::{PaymentCheck, PaymentCheckPolicy, PaymentKind, User, store_now};
use crate::reports::{BankPayment, StoreDays};

/// Without a date, the page shows today.
#[laravel::query]
pub struct PaymentCheckFilters {
    #[validate(today_or_before)]
    date: Option<Date>,
}

/// QRIS and transfer money taken on a day, for pemilik to tick off as they find it in the account.
pub async fn index(user: Authenticated<User>, Query(filters): Query<PaymentCheckFilters>) -> laravel::Result<Page> {
    user.authorize(PaymentCheckPolicy::manage, ()).await?;

    let date = filters.date.unwrap_or(store_now()?.date());

    Ok(inertia::render(
        "PaymentChecks/Index",
        props! {
            date,
            payments => BankPayment::during(StoreDays::single(date)).await?,
        },
    ))
}

#[laravel::input]
#[validate(authorize(PaymentCheckPolicy::manage))]
pub struct NewPaymentCheck {
    #[validate(required)]
    kind: PaymentKind,
    /// Of the sale, order, or bon payment.
    #[validate(required)]
    id: u64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewPaymentCheck>,
) -> laravel::Result<Redirect> {
    actions::payment_checks::check(&user, input.kind, input.id).await?;

    Ok(Redirect::back())
}

/// Takes the tick back. It stays on record, for Aktivitas.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    payment_check: PaymentCheck,
) -> laravel::Result<Redirect> {
    user.authorize(PaymentCheckPolicy::manage, ()).await?;
    actions::payment_checks::uncheck(&user, &payment_check).await?;

    Ok(Redirect::back())
}
