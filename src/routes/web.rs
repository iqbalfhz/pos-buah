use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{dashboard, packings, prices, products, sessions, stock_entries, stock_losses};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", dashboard::show);
        route.post("/logout", sessions::destroy);

        resource!(products);
        resource!(prices).single();
        resource!(stock_entries);
        resource!(stock_losses);
        resource!(packings);
    });

    route.fallback(async || laravel::abort(404));
}
