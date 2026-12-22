use app::models::{Role, User};
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn everyone_sees_their_own_profile(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().with_pin("482915").on_shift().create().await?;

    app.get("/profile/edit")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("Profile/Edit")
        .equals("user.username", kasir.username.as_str())
        .has("user.pin_set_at")
        .missing("user.pin_hash")
        .missing("user.password");

    Ok(())
}

#[laravel::test]
async fn a_new_name_needs_no_password(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().with_pin("482915").on_shift().create().await?;

    // The form sends every field, the blank ones as "".
    app.put("/profile")
        .acting_as(&kasir)
        .json(json!({
            "name": "Rina Wati",
            "current_password": "",
            "password": "",
            "password_confirmation": "",
            "pin": "",
            "pin_confirmation": "",
        }))
        .await
        .assert_redirect_to("/profile/edit");

    let kasir = User::find_or_fail(kasir.id).await?;
    assert_eq!(kasir.name, "Rina Wati");
    assert!(hash::check("password", &kasir.password).await);
    assert!(has_pin(&kasir, "482915").await);

    Ok(())
}

#[laravel::test]
async fn a_new_password_or_pin_needs_the_current_password(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().with_pin("482915").on_shift().create().await?;
    let change = |current: &str| {
        json!({
            "name": kasir.name,
            "current_password": current,
            "password": "rahasia-baru",
            "password_confirmation": "rahasia-baru",
            "pin": "135790",
            "pin_confirmation": "135790",
        })
    };

    app.put("/profile")
        .acting_as(&kasir)
        .json(change("salah"))
        .await
        .assert_invalid(&["current_password"]);
    let unchanged = User::find_or_fail(kasir.id).await?;
    assert!(hash::check("password", &unchanged.password).await);
    assert!(has_pin(&unchanged, "482915").await);

    app.put("/profile")
        .acting_as(&kasir)
        .json(change("password"))
        .await
        .assert_redirect_to("/profile/edit");
    let changed = User::find_or_fail(kasir.id).await?;
    assert!(hash::check("rahasia-baru", &changed.password).await);
    assert!(has_pin(&changed, "135790").await);
    // The cashier PC sees the PIN it knows was replaced...
    assert!(changed.pin_set_at > unchanged.pin_set_at);

    Ok(())
}

#[laravel::test]
async fn a_new_password_and_pin_are_typed_twice(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;

    app.put("/profile")
        .acting_as(&kasir)
        .json(json!({
            "name": kasir.name,
            "current_password": "password",
            "password": "rahasia-baru",
            "password_confirmation": "rahasia-lain",
            "pin": "135790",
            "pin_confirmation": "135791",
        }))
        .await
        .assert_invalid(&["password", "pin"]);

    Ok(())
}

#[laravel::test]
async fn a_new_pin_has_six_digits(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;

    app.put("/profile")
        .acting_as(&kasir)
        .json(json!({
            "name": kasir.name,
            "current_password": "password",
            "pin": "1357",
            "pin_confirmation": "1357",
        }))
        .await
        .assert_invalid(&["pin"]);

    Ok(())
}

#[laravel::test]
async fn the_profile_leaves_the_username_and_role_alone(app: Application) -> laravel::Result<()> {
    let kasir = create!(User::factory().on_shift() { username: "rina" }).await?;

    app.put("/profile")
        .acting_as(&kasir)
        .json(json!({ "name": "Rina", "username": "bos", "role": "pemilik", "is_active": false }))
        .await
        .assert_redirect_to("/profile/edit");

    let kasir = User::find_or_fail(kasir.id).await?;
    assert_eq!(kasir.username, "rina");
    assert_eq!(kasir.role, Role::Karyawan);
    assert!(kasir.is_active);

    Ok(())
}

#[laravel::test]
async fn guessing_the_current_password_is_limited(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let change = |current: &str| {
        json!({
            "name": kasir.name,
            "current_password": current,
            "password": "rahasia-baru",
            "password_confirmation": "rahasia-baru",
        })
    };

    for guess in ["salah", "salah", "salah", "salah", "salah", "password"] {
        app.put("/profile")
            .acting_as(&kasir)
            .json(change(guess))
            .await
            .assert_invalid(&["current_password"]);
    }
    assert!(hash::check("password", &User::find_or_fail(kasir.id).await?.password).await);

    Ok(())
}

async fn has_pin(user: &User, pin: &str) -> bool {
    match &user.pin_hash {
        Some(hash) => hash::check(pin, hash).await,
        None => false,
    }
}
