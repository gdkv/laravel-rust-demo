use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bank_accounts", |table| {
            table.id();
            table.timestamp("published_at").nullable();
            table.timestamps();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("body").nullable();
            table.integer("balance").default(0);


            table.index(["user_id"]);
        })
        .await
}
