use app::models::{Customer, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn karyawan_see_debts_but_cannot_manage_customers(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let customer = create!(Customer::factory() {
        phone: Some(String::from("0812")),
        note: Some(String::from("Warung depan pasar")),
    })
    .await?;

    // Karyawan look up what a customer owes, without their phone or note.
    app.get("/customers")
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .component("Customers/Index")
        .equals("can_manage", false)
        .equals("customers.0.debt", 0)
        .equals("customers.0.phone", json!(null))
        .equals("customers.0.note", json!(null));
    app.get(format!("/customers/{}", customer.id))
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .component("Customers/Show")
        .equals("can_manage", false)
        .equals("customer.phone", json!(null))
        .equals("customer.note", json!(null));

    app.get("/customers/create")
        .acting_as(&karyawan)
        .await
        .assert_forbidden();
    app.post("/customers")
        .acting_as(&karyawan)
        .form([("name", "Bu Siti")])
        .await
        .assert_forbidden();
    app.get(format!("/customers/{}/edit", customer.id))
        .acting_as(&karyawan)
        .await
        .assert_forbidden();
    app.put(format!("/customers/{}", customer.id))
        .acting_as(&karyawan)
        .form([("name", "Ganti"), ("debt_limit", ""), ("is_active", "1")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn pemilik_adds_a_customer(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.post("/customers")
        .acting_as(&pemilik)
        .form([
            ("name", "Bu Siti"),
            ("phone", "0812 3456 7890"),
            ("note", "Warung depan pasar"),
            ("debt_limit", "500000"),
        ])
        .await
        .assert_redirect_to("/customers");

    let customer = Customer::first_where(Customer::name.eq("Bu Siti"))
        .await?
        .expect("the customer should be created");

    assert_eq!(customer.phone.as_deref(), Some("0812 3456 7890"));
    assert_eq!(customer.note.as_deref(), Some("Warung depan pasar"));
    assert_eq!(customer.debt_limit, Some(500_000));
    assert!(customer.is_active);

    Ok(())
}

#[laravel::test]
async fn an_empty_limit_means_no_limit_and_zero_means_no_bon(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.post("/customers")
        .acting_as(&pemilik)
        .form([("name", "Pak Darto"), ("phone", ""), ("note", ""), ("debt_limit", "")])
        .await
        .assert_redirect_to("/customers");
    app.post("/customers")
        .acting_as(&pemilik)
        .form([("name", "Mbak Rani"), ("debt_limit", "0")])
        .await
        .assert_redirect_to("/customers");

    let darto = Customer::first_where(Customer::name.eq("Pak Darto")).await?.unwrap();
    assert_eq!((darto.phone, darto.note, darto.debt_limit), (None, None, None));
    let rani = Customer::first_where(Customer::name.eq("Mbak Rani")).await?.unwrap();
    assert_eq!(rani.debt_limit, Some(0));

    Ok(())
}

#[laravel::test]
async fn customer_names_are_unique(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    create!(Customer::factory() { name: "Bu Siti" }).await?;

    app.post("/customers")
        .acting_as(&pemilik)
        .form([("name", "bu siti")])
        .await
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn pemilik_searches_customers_by_name(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    create!(Customer::factory() { name: "Bu Siti", phone: Some(String::from("0812")) }).await?;
    create!(Customer::factory() { name: "Pak Darto" }).await?;

    app.get("/customers?search=siti")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Customers/Index")
        .equals("can_manage", true)
        .has_count("customers", 1)
        .equals("customers.0.name", "Bu Siti")
        .equals("customers.0.phone", "0812");

    Ok(())
}

#[laravel::test]
async fn pemilik_edits_deactivates_and_reactivates_a_customer(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let customer =
        create!(Customer::factory() { name: "Bu Siti", phone: Some(String::from("0812")), debt_limit: Some(500_000) })
            .await?;
    let url = format!("/customers/{}", customer.id);

    app.put(&url)
        .acting_as(&pemilik)
        .form([
            ("name", "Bu Siti (warung)"),
            ("phone", ""),
            ("note", ""),
            ("debt_limit", ""),
        ])
        .await
        .assert_redirect_to("/customers");

    let customer = Customer::find_or_fail(customer.id).await?;
    assert_eq!(customer.name, "Bu Siti (warung)");
    assert_eq!((customer.phone, customer.debt_limit), (None, None));
    assert!(!customer.is_active);

    app.put(&url)
        .acting_as(&pemilik)
        .form([
            ("name", "Bu Siti (warung)"),
            ("debt_limit", "250000"),
            ("is_active", "1"),
        ])
        .await
        .assert_redirect_to("/customers");

    let customer = Customer::find_or_fail(customer.id).await?;
    assert_eq!(customer.debt_limit, Some(250_000));
    assert!(customer.is_active);

    Ok(())
}
