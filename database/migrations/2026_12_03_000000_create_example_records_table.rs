use laravel::db::AnyTransaction;

/// Sample package migration. Replace or remove it with your package's tables.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("example_records", |table| {
            table.id();
            table.string("name");
            table.timestamps();
        })
        .await
}
