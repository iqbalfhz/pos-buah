pub mod cancellations;

use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::payrolls::UnpaidWork;
use crate::http::handlers::Cancelling;
use crate::models::{Advance, Payroll, PayrollPolicy, Role, User, store_now};

#[derive(Serialize)]
struct UnpaidKaryawan {
    id: u64,
    name: String,
    shift_wage: u32,
    shift_count: u32,
    overtime_minutes: u32,
    overtime_wage: u32,
    wages: i64,
    waiting_shifts: usize,
}

/// What a karyawan still owes on kasbon, zero too, so each one has a way to the kasbon page.
#[derive(Serialize)]
struct OwedAdvances {
    id: u64,
    name: String,
    owed: i64,
}

#[derive(Serialize)]
struct Payment {
    #[serde(flatten)]
    payroll: Payroll,
    karyawan: String,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(PayrollPolicy::view_any, ()).await?;

    let karyawan = User::query()
        .filter(User::role.eq(Role::Karyawan))
        .order_by(User::name)
        .get()
        .await?;

    Ok(inertia::render(
        "Payrolls/Index",
        props! {
            unpaid => unpaid(&karyawan).await?,
            payments => payments(&karyawan).await?,
            advances => owed_advances(&karyawan).await?,
        },
    ))
}

pub async fn show(user: Authenticated<User>, payroll: Payroll) -> laravel::Result<Page> {
    user.authorize(PayrollPolicy::view_any, ()).await?;

    let cancelling = Cancelling::of(payroll.cancelled_by, payroll.cancel_reason.as_deref()).await?;
    let can_cancel = payroll.cancelled_at.is_none() && user.can(PayrollPolicy::cancel, &payroll).await?;
    let payment = Payment {
        karyawan: User::find_or_fail(payroll.user_id).await?.name,
        payroll,
    };

    Ok(inertia::render(
        "Payrolls/Show",
        props! { payroll => payment, cancelling, can_cancel },
    ))
}

async fn unpaid(karyawan: &[User]) -> laravel::Result<Vec<UnpaidKaryawan>> {
    let today = store_now()?.date();
    let mut unpaid = Vec::new();

    for user in karyawan {
        let work = UnpaidWork::until(user, today).await?;
        if work.shifts.is_empty() && work.waiting.is_empty() {
            continue;
        }
        unpaid.push(UnpaidKaryawan {
            id: user.id,
            name: user.name.clone(),
            shift_wage: user.shift_wage,
            shift_count: work.shift_count,
            overtime_minutes: work.overtime_minutes,
            overtime_wage: user.overtime_wage,
            wages: work.wages(user),
            waiting_shifts: work.waiting.len(),
        });
    }

    Ok(unpaid)
}

async fn payments(karyawan: &[User]) -> laravel::Result<Vec<Payment>> {
    let names: HashMap<u64, &str> = karyawan.iter().map(|user| (user.id, user.name.as_str())).collect();
    let payrolls = Payroll::query().order_by(Payroll::id.desc()).get().await?;

    Ok(payrolls
        .into_iter()
        .map(|payroll| Payment {
            karyawan: names[&payroll.user_id].to_owned(),
            payroll,
        })
        .collect())
}

async fn owed_advances(karyawan: &[User]) -> laravel::Result<Vec<OwedAdvances>> {
    let mut owed = Vec::with_capacity(karyawan.len());
    for user in karyawan {
        owed.push(OwedAdvances {
            id: user.id,
            name: user.name.clone(),
            owed: Advance::owed_by(user.id).await?,
        });
    }

    Ok(owed)
}
