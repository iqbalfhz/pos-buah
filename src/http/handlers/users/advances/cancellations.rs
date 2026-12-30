use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::users::advances;
use crate::models::{Advance, AdvancePolicy, User};

#[laravel::input]
#[validate(authorize(AdvancePolicy::cancel, route("advance")))]
pub struct NewCancellation {
    #[validate(required.message("Tulis alasan pembatalan."), max_length(255))]
    reason: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    advance: Advance,
    Valid(input): Valid<NewCancellation>,
) -> laravel::Result<Redirect> {
    actions::advances::cancel(&user, &advance, &input.reason).await?;
    let account = User::find_or_fail(advance.user_id).await?;

    Ok(redirect!(advances::index, account.id).with("status", "Kasbon dibatalkan."))
}
