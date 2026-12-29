use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Settings, Shift, ShiftDrawer, ShiftPolicy, User};
use crate::reports::ShiftSales;

/// A closed shift's sales and drawer on receipt paper, for handing the drawer over.
pub async fn show(user: Authenticated<User>, shift: Shift) -> laravel::Result<Page> {
    user.authorize(ShiftPolicy::print, &shift).await?;

    // Not `shift`, which every page shares as the user's open shift.
    Ok(inertia::render(
        "Shifts/Receipt/Show",
        props! {
            cashier => User::find_or_fail(shift.user_id).await?.name,
            sales => ShiftSales::of(&shift).await?,
            drawer => ShiftDrawer::of(&shift).await?,
            settings => Settings::current().await?,
            shown_shift => shift,
        },
    ))
}
