pub mod cancellations;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions;
use crate::http::handlers::Drawer;
use crate::models::{Advance, AdvancePolicy, Payroll, User};

#[laravel::input]
#[validate(authorize(AdvancePolicy::manage, route("user")))]
pub struct NewAdvance {
    #[validate(
        required.message("Isi jumlah kasbon."),
        min_value(1).message("Isi jumlah kasbon."),
        max_value(100_000_000).message("Paling banyak Rp100.000.000.")
    )]
    amount: u32,
    #[validate(max_length(255))]
    note: Option<String>,
    #[validate(required.message("Pilih dari laci atau di luar laci."))]
    from_drawer: bool,
}

/// One kasbon as the page lists it.
#[derive(Serialize)]
struct Listed {
    id: u64,
    amount: u32,
    note: Option<String>,
    from_drawer: bool,
    /// The pemilik who gave it.
    recorded_by: String,
    created_at: Timestamp,
    cancelled_at: Option<Timestamp>,
    cancel_reason: Option<String>,
    can_cancel: bool,
}

/// A karyawan's kasbon, the latest first, what they still owe, and the wages that paid it back.
pub async fn index(Authenticated(user): Authenticated<User>, account: User) -> laravel::Result<Page> {
    user.authorize(AdvancePolicy::manage, &account).await?;

    let deductions = Payroll::query()
        .filter(Payroll::user_id.eq(account.id))
        .filter(Payroll::cancelled_at.is_null())
        .filter(Payroll::advance_deduction.gt(0))
        .order_by(Payroll::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Users/Advances/Index",
        props! {
            owed => Advance::owed_by(account.id).await?,
            advances => listed(&user, &account).await?,
            deductions,
            drawer => Drawer::running().await?,
            account,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    account: User,
    Valid(input): Valid<NewAdvance>,
) -> laravel::Result<Redirect> {
    actions::advances::record(&user, &account, input.amount, input.note.as_deref(), input.from_drawer).await?;

    Ok(redirect!(index, account.id).with("status", format!("Kasbon {} dicatat.", account.name)))
}

async fn listed(user: &User, account: &User) -> laravel::Result<Vec<Listed>> {
    let advances = Advance::query()
        .filter(Advance::user_id.eq(account.id))
        .order_by(Advance::id.desc())
        .get()
        .await?;
    let mut listed = Vec::with_capacity(advances.len());

    for advance in advances {
        listed.push(Listed {
            can_cancel: can_cancel(user, &advance).await?,
            recorded_by: User::find_or_fail(advance.recorded_by).await?.name,
            from_drawer: advance.shift_id.is_some(),
            id: advance.id,
            amount: advance.amount,
            note: advance.note,
            created_at: advance.created_at,
            cancelled_at: advance.cancelled_at,
            cancel_reason: advance.cancel_reason,
        });
    }

    Ok(listed)
}

/// Shown only where cancelling would work.
async fn can_cancel(user: &User, advance: &Advance) -> laravel::Result<bool> {
    Ok(advance.cancelled_at.is_none()
        && user.can(AdvancePolicy::cancel, advance).await?
        && actions::advances::is_unpaid(advance).await?)
}
