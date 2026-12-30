use std::collections::BTreeMap;

use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::actions;
use crate::actions::shifts::{OfflineClosing, OfflineShift};
use crate::models::{OfflinePass, STORE_TIMEZONE, Shift, ShiftKind, User, cash_total};

#[laravel::input]
#[validate(authenticated)]
pub struct NewOfflineShift {
    #[validate(required)]
    uuid: Uuid,
    #[validate(required)]
    offline_pass: String,
    #[validate(required)]
    kind: ShiftKind,
    #[validate(required)]
    opening_cash: u32,
    #[validate(required)]
    opened_at: Timestamp,
    closed_at: Option<Timestamp>,
    counted_cash: Option<u32>,
    #[validate(each(max_value(10_000)))]
    cash_count: Option<BTreeMap<u32, u32>>,
}

/// Takes in a shift the cashier's browser opened or closed while offline. The browser forgets it only after a 204.
pub async fn store(Valid(input): Valid<NewOfflineShift>) -> laravel::Result<NoContent> {
    let Some(cashier) = OfflinePass::cashier(&input.offline_pass).await? else {
        invalid!(offline_pass => "Kasir shift ini tidak dikenali.");
    };

    match Shift::query().filter(Shift::uuid.eq(input.uuid)).first().await? {
        Some(shift) if shift.user_id != cashier.id => invalid!(uuid => "Shift ini milik kasir lain."),
        Some(_) => {}
        None => reject_wrong_kind(&cashier, &input)?,
    }

    // A PC clock that runs ahead can't push a shift into the future.
    let now = laravel::now().timestamp();
    // Older cashier screens counted the drawer as one sum.
    let counted_cash = match &input.cash_count {
        Some(count) => Some(cash_total(count)?),
        None => input.counted_cash,
    };
    let closing = match (input.closed_at, counted_cash) {
        (Some(closed_at), Some(counted_cash)) => Some(OfflineClosing {
            closed_at: closed_at.min(now),
            counted_cash,
            cash_count: input.cash_count,
        }),
        _ => None,
    };
    let shift = OfflineShift {
        uuid: input.uuid,
        kind: input.kind,
        opening_cash: input.opening_cash,
        opened_at: input.opened_at.min(now),
        closing,
    };
    actions::shifts::record_offline(&cashier, &shift).await?;

    Ok(NoContent)
}

fn reject_wrong_kind(cashier: &User, input: &NewOfflineShift) -> laravel::Result<()> {
    let opened_at = input.opened_at.in_tz(STORE_TIMEZONE)?;
    if !ShiftKind::choices_for(cashier, &opened_at).contains(&input.kind) {
        invalid!(kind => "Shift ini tidak bisa dibuka di jam itu.");
    }

    Ok(())
}
