use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::expenses;
use crate::models::{Expense, ExpensePolicy, User};

#[laravel::input]
#[validate(authorize(ExpensePolicy::manage))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    expense: Expense,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    actions::expenses::cancel(&user, &expense, &input.reason).await?;

    Ok(expenses::month_of(&expense).with("status", "Biaya dibatalkan dan keluar dari Laporan."))
}
