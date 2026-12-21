use app::models::User;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const PROXY: [u8; 4] = [10, 0, 1, 5];
const LOGINS_PER_ADDRESS: usize = 20;

#[laravel::test]
async fn every_page_tells_the_browser_to_protect_it(app: Application) {
    for url in ["/login", "/halaman-yang-tidak-ada", "/robots.txt"] {
        let page = app.get(url).await;

        let policy = page.header("content-security-policy").unwrap_or_default();
        assert!(policy.contains("default-src 'self'"), "{url}: {policy}");
        assert!(!policy.contains("unsafe-inline"), "{url}: {policy}");
        page.assert_header("referrer-policy", "same-origin")
            .assert_header("cross-origin-opener-policy", "same-origin")
            .assert_header("permissions-policy", "camera=(), geolocation=(), microphone=()")
            .assert_header_missing("strict-transport-security");
    }
}

#[laravel::test]
async fn browsers_stay_on_https(app: Application) {
    app.get("/login")
        .with_ip(PROXY)
        .header("x-forwarded-proto", "https")
        .await
        .assert_header("strict-transport-security", "max-age=31536000");
}

/// Otherwise the Back button shows the last user's report after they log out.
#[laravel::test]
async fn browsers_keep_no_copy_of_a_page(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store");

    Ok(())
}

#[laravel::test]
async fn the_starter_kits_open_routes_are_gone(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().create().await?;

    app.get("/api/version").await.assert_not_found();
    app.post("/broadcasting/auth")
        .acting_as(&karyawan)
        .form([("socket_id", "1.1"), ("channel_name", "private-example-channel")])
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn search_engines_stay_out(app: Application) {
    app.get("/robots.txt").await.assert_see("Disallow: /");
}

#[laravel::test]
async fn one_address_cannot_try_many_usernames(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        username: "rina",
        password: "rahasia123",
    })
    .await?;

    for attempt in 0..LOGINS_PER_ADDRESS {
        log_in(&app, "203.0.113.7", &format!("tebakan{attempt}"))
            .await
            .assert_invalid(&["username"]);
    }

    log_in(&app, "203.0.113.7", "rina").await.assert_status(429);
    // Everyone comes through the same proxy, so the limit must follow the address behind it...
    log_in(&app, "203.0.113.8", "rina").await.assert_redirect_to("/");

    Ok(())
}

/// Logs in through the server's proxy, which reports where the visitor came from.
async fn log_in(app: &Application, address: &str, username: &str) -> TestResponse {
    app.post("/login")
        .with_ip(PROXY)
        .header("x-forwarded-for", address)
        .json(json!({ "username": username, "password": "rahasia123" }))
        .await
}
