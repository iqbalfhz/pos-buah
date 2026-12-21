use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::CacheHeaders;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, security_headers};
use crate::models::User;
use crate::routes;

/// The server's proxy reaches the app over one of these, and reports the visitor's own address.
const PRIVATE_NETWORKS: [&str; 4] = ["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "fc00::/7"];

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.trust_proxies(PRIVATE_NETWORKS).append(security_headers);
            middleware.web(|web| {
                // Keeps the Back button from showing the last user's pages after they log out.
                web.append(CacheHeaders::new().no_store())
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
