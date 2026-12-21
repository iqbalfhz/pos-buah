use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::{str, view};

const NONCE_LENGTH: usize = 32;
const ONE_YEAR_ON_HTTPS: &str = "max-age=31536000";

/// Lets the browser load only this server's own files, and tells it to stay on HTTPS.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let app = &laravel::config().app;
    let is_https = request.is_secure();
    // `npm run dev` serves scripts and styles from Vite's own address, which the policy would block.
    let runs_vite = app.env.is_local() && app.public_path("hot").exists();
    let nonce = str::random(NONCE_LENGTH);
    view::use_csp_nonce(&nonce);

    let mut response = next
        .run(request)
        .await
        .with_header("referrer-policy", "same-origin")
        .with_header("cross-origin-opener-policy", "same-origin")
        .with_header("permissions-policy", "camera=(), geolocation=(), microphone=()");
    if !runs_vite {
        response = response.with_header("content-security-policy", content_security_policy(&nonce));
    }
    if is_https {
        response = response.with_header("strict-transport-security", ONE_YEAR_ON_HTTPS);
    }

    response
}

fn content_security_policy(nonce: &str) -> String {
    format!(
        "default-src 'self'; script-src 'self' 'nonce-{nonce}'; style-src 'self' 'nonce-{nonce}'; \
         img-src 'self' data:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'"
    )
}
