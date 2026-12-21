mod accounts;
mod handle_inertia_requests;
mod shifts;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use accounts::require_active_account;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use shifts::require_open_shift;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
