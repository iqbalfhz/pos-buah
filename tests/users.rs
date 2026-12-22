use app::models::{Role, User};
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_create_command_makes_an_account_that_can_log_in(app: Application) -> laravel::Result<()> {
    app.command("user:create")
        .expects_question("Nama lengkap", "Bang Iqbal")
        .expects_question("Username", "Iqbal")
        .expects_choice("Peran", Role::Pemilik)
        .expects_password("Password", "rahasia123")
        .await
        .assert_successful();

    let user = User::first_where(User::username.eq("iqbal"))
        .await?
        .expect("the command should create the account");

    assert_eq!(user.role, Role::Pemilik);

    app.post("/login")
        .form([("username", "iqbal"), ("password", "rahasia123")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_create_command_rejects_a_taken_username(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "rina" }).await?;

    app.command("user:create")
        .expects_question("Nama lengkap", "Rina Lain")
        .expects_question("Username", "rina")
        .await
        .assert_failed()
        .assert_error_output_contains("sudah dipakai");

    Ok(())
}

#[laravel::test]
async fn only_pemilik_accounts_are_pemilik(_app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().create().await?;

    assert!(pemilik.is_pemilik());
    assert!(!karyawan.is_pemilik());

    Ok(())
}

#[laravel::test]
async fn pemilik_create_karyawan_accounts(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.post("/users")
        .acting_as(&pemilik)
        .json(json!({
            "name": "Rina Wati",
            "username": "Rina",
            "password": "rahasia123",
            "pin": "482915",
            "role": "pemilik",
        }))
        .await
        .assert_redirect_to("/users");

    let rina = find("rina").await?;
    assert_eq!((rina.role, rina.is_active), (Role::Karyawan, true));
    assert!(has_pin(&rina, "482915").await);

    app.post("/login")
        .form([("username", "rina"), ("password", "rahasia123")])
        .await
        .assert_authenticated_as(&rina);

    Ok(())
}

#[laravel::test]
async fn bad_account_details_are_rejected(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    create!(User::factory() { username: "rina" }).await?;

    for (username, password, pin, field) in [
        ("RINA", "rahasia123", "482915", "username"),
        ("rina wati", "rahasia123", "482915", "username"),
        ("budi", "pendek", "482915", "password"),
        ("budi", "rahasia123", "4829", "pin"),
        ("budi", "rahasia123", "48291a", "pin"),
    ] {
        app.post("/users")
            .acting_as(&pemilik)
            .json(json!({ "name": "Budi", "username": username, "password": password, "pin": pin }))
            .await
            .assert_invalid(&[field]);
    }

    assert_eq!(User::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn a_blank_password_and_pin_stay_as_they_were(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = create!(User::factory() {
        username: "rina",
        pin_hash: "482915",
    })
    .await?;

    app.put(format!("/users/{}", rina.id))
        .acting_as(&pemilik)
        .json(json!({ "name": "Rina Wati", "username": "rina", "password": "", "pin": "", "is_active": true }))
        .await
        .assert_redirect_to("/users");

    let rina = find("rina").await?;
    assert_eq!(rina.name, "Rina Wati");
    assert!(hash::check("password", &rina.password).await);
    assert!(has_pin(&rina, "482915").await);

    Ok(())
}

#[laravel::test]
async fn a_new_password_ends_the_karyawans_session(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = create!(User::factory().on_shift() { username: "rina" }).await?;
    let session = app
        .post("/login")
        .form([("username", "rina"), ("password", "password")])
        .await;
    app.get("/").with_cookies_from(&session).await.assert_ok();

    app.put(format!("/users/{}", rina.id))
        .acting_as(&pemilik)
        .json(json!({ "name": "Rina", "username": "rina", "password": "rahasia-baru", "is_active": true }))
        .await
        .assert_redirect_to("/users");

    app.get("/")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");
    assert!(hash::check("rahasia-baru", &find("rina").await?.password).await);

    Ok(())
}

#[laravel::test]
async fn inactive_accounts_are_logged_out(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = create!(User::factory().on_shift() { username: "rina" }).await?;
    let session = app
        .post("/login")
        .form([("username", "rina"), ("password", "password")])
        .await;

    app.put(format!("/users/{}", rina.id))
        .acting_as(&pemilik)
        .json(json!({ "name": "Rina", "username": "rina" }))
        .await
        .assert_redirect_to("/users");

    app.get("/")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login")
        .assert_guest()
        .assert_session_has("status", "Akun ini sudah nonaktif. Hubungi pemilik toko.");

    let login = app
        .post("/login")
        .form([("username", "rina"), ("password", "password")])
        .await;
    for url in ["/", "/sales/create", "/shifts/create"] {
        app.get(url)
            .with_cookies_from(&login)
            .await
            .assert_redirect_to("/login");
    }

    Ok(())
}

#[laravel::test]
async fn pemilik_confirm_their_own_new_password(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { username: "iqbal" }).await?;
    let account = format!("/users/{}", pemilik.id);
    let new_password = |current: &str| {
        json!({
            "name": "Bang Iqbal",
            "username": "iqbal",
            "password": "rahasia-baru",
            "current_password": current,
        })
    };

    app.put(&account)
        .acting_as(&pemilik)
        .json(new_password("salah"))
        .await
        .assert_invalid(&["current_password"]);
    assert!(hash::check("password", &find("iqbal").await?.password).await);

    app.put(&account)
        .acting_as(&pemilik)
        .json(new_password("password"))
        .await
        .assert_redirect_to("/users");

    let pemilik = find("iqbal").await?;
    assert!(hash::check("rahasia-baru", &pemilik.password).await);
    assert!(pemilik.is_active, "pemilik can't deactivate themselves");

    Ok(())
}

#[laravel::test]
async fn pemilik_confirm_their_own_new_pin(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() {
        username: "iqbal",
        pin_hash: "482915",
    })
    .await?;
    let own_account = format!("/users/{}", pemilik.id);
    let new_pin = |username: &str, current: &str| {
        json!({
            "name": username,
            "username": username,
            "pin": "135790",
            "current_password": current,
            "is_active": true,
        })
    };

    app.put(&own_account)
        .acting_as(&pemilik)
        .json(new_pin("iqbal", ""))
        .await
        .assert_invalid(&["current_password"]);
    assert!(has_pin(&find("iqbal").await?, "482915").await);

    app.put(&own_account)
        .acting_as(&pemilik)
        .json(new_pin("iqbal", "password"))
        .await
        .assert_redirect_to("/users");
    assert!(has_pin(&find("iqbal").await?, "135790").await);

    // A karyawan who forgot their PIN gets a new one from pemilik, without pemilik's password...
    let rina = create!(User::factory() { username: "rina" }).await?;
    app.put(format!("/users/{}", rina.id))
        .acting_as(&pemilik)
        .json(new_pin("rina", ""))
        .await
        .assert_redirect_to("/users");
    assert!(has_pin(&find("rina").await?, "135790").await);

    Ok(())
}

#[laravel::test]
async fn guessing_the_current_password_is_limited(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { username: "iqbal" }).await?;
    let account = format!("/users/{}", pemilik.id);
    let new_password = |current: &str| {
        json!({
            "name": pemilik.name,
            "username": "iqbal",
            "password": "rahasia-baru",
            "current_password": current,
        })
    };

    for guess in ["salah", "salah", "salah", "salah", "salah", "password"] {
        app.put(&account)
            .acting_as(&pemilik)
            .json(new_password(guess))
            .await
            .assert_invalid(&["current_password"]);
    }
    assert!(hash::check("password", &find("iqbal").await?.password).await);

    Ok(())
}

#[laravel::test]
async fn accounts_are_managed_by_pemilik(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let other_pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().on_shift().create().await?;
    let details = json!({ "name": "Budi", "username": "budi", "password": "rahasia123", "is_active": true });

    app.get("/users")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Users/Index")
        .has_count("accounts", 2)
        .missing("accounts.0.password")
        .missing("accounts.0.pin_hash");
    app.put(format!("/users/{}", other_pemilik.id))
        .acting_as(&pemilik)
        .json(details.clone())
        .await
        .assert_forbidden();

    app.get("/users").acting_as(&karyawan).await.assert_forbidden();
    app.post("/users")
        .acting_as(&karyawan)
        .json(details.clone())
        .await
        .assert_forbidden();
    app.put(format!("/users/{}", karyawan.id))
        .acting_as(&karyawan)
        .json(details)
        .await
        .assert_forbidden();

    Ok(())
}

async fn find(username: &str) -> laravel::Result<User> {
    User::query().filter(User::username.eq(username)).first_or_fail().await
}

async fn has_pin(user: &User, pin: &str) -> bool {
    match &user.pin_hash {
        Some(hash) => hash::check(pin, hash).await,
        None => false,
    }
}
