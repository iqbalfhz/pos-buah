use laravel::db::{self, Transaction, col, values};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("shifts", |table| {
            table.boolean("needs_review").default(false);
            table.boolean("pay_refused").default(false);
        })
        .await?;

    // Unpaid offline shifts already here wait for pemilik, like the ones that arrive from now on.
    let karyawan = db::table("users").select(["id"]).filter(col("role").eq("karyawan"));
    db::table("shifts")
        .filter(col("is_offline").eq(true))
        .filter(col("payroll_id").is_null())
        .filter(col("user_id").is_in(karyawan))
        .update(values! { needs_review: true })
        .await?;

    Ok(())
}
