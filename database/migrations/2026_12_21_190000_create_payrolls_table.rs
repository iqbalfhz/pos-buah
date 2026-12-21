use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.integer("shift_wage").unsigned().default(0);
            table.integer("overtime_wage").unsigned().default(0);
        })
        .await?;

    tx.schema()
        .create("payrolls", |table| {
            table.id();
            table.foreign_id("user_id").constrained();
            table.date("first_day");
            table.date("last_day");
            table.integer("shift_count").unsigned();
            table.integer("shift_wage").unsigned();
            table.integer("overtime_minutes").unsigned();
            table.integer("overtime_wage").unsigned();
            table.integer("bonus").unsigned();
            table.integer("deduction").unsigned();
            table.string("note").nullable();
            table.integer("total").unsigned();
            table.timestamp("created_at");
        })
        .await?;

    tx.schema()
        .alter("shifts", |table| {
            table.foreign_id("payroll_id").nullable().constrained();
        })
        .await
}
