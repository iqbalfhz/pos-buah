pub mod cancellations;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions;
use crate::http::handlers::Cancelling;
use crate::models::{CashOut, CashOutKind, CashOutPolicy, Shift, User};
use crate::reports::CashOutEntry;

#[laravel::input]
#[validate(authenticated)]
pub struct NewCashOut {
    #[validate(required.message("Pilih biaya toko atau diambil pemilik."))]
    kind: CashOutKind,
    #[validate(required, min_value(1).message("Isi jumlah uang yang diambil."))]
    amount: u32,
    #[validate(required.message("Tulis untuk apa uangnya."), max_length(255))]
    note: String,
}

/// The drawer money comes out of: its shift, who runs it, what it should hold, and what left it.
#[derive(Serialize)]
struct Drawer {
    shift_id: u64,
    cashier: String,
    expected_cash: i64,
    cash_outs: Vec<CashOutEntry>,
}

impl Drawer {
    async fn of(shift: &Shift) -> laravel::Result<Drawer> {
        Ok(Drawer {
            shift_id: shift.id,
            cashier: User::find_or_fail(shift.user_id).await?.name,
            expected_cash: shift.expected_cash().await?,
            cash_outs: CashOutEntry::from_drawer(shift).await?,
        })
    }
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let drawer = match drawer_shift(&user).await? {
        Some(shift) => Some(Drawer::of(&shift).await?),
        None => None,
    };

    Ok(inertia::render("CashOuts/Create", props! { drawer }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewCashOut>,
) -> laravel::Result<Redirect> {
    let Some(shift) = drawer_shift(&user).await? else {
        invalid!(amount => "Belum ada shift yang buka, jadi belum ada uang di laci.");
    };

    actions::cash_outs::record(&user, &shift, input.kind, input.amount, &input.note).await?;

    Ok(redirect!(create).with("status", "Kas keluar dicatat."))
}

pub async fn show(user: Authenticated<User>, cash_out: CashOut) -> laravel::Result<Page> {
    user.authorize(CashOutPolicy::view, &cash_out).await?;

    let shift = Shift::find_or_fail(cash_out.shift_id).await?;
    let cashier = User::find_or_fail(shift.user_id).await?.name;
    let cancelling = Cancelling::of(cash_out.cancelled_by, cash_out.cancel_reason.as_deref()).await?;
    let can_cancel = cash_out.cancelled_at.is_none() && user.can(CashOutPolicy::cancel, &cash_out).await?;

    // Not `shift`, which every page shares as the user's open shift.
    Ok(inertia::render(
        "CashOuts/Show",
        props! {
            cash_out => CashOutEntry::of(&cash_out).await?,
            drawer_shift => shift,
            cashier,
            cancelling,
            can_cancel,
        },
    ))
}

/// Karyawan take money from their own open shift. Pemilik take it from whichever shift is running,
/// since the store has one drawer.
async fn drawer_shift(user: &User) -> laravel::Result<Option<Shift>> {
    if user.is_pemilik() {
        return Shift::running().await;
    }

    Shift::open_for(user).await
}
