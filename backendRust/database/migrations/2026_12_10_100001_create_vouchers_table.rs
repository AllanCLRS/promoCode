use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("vouchers", |table| {
            table.uuid("id").primary();
            // As displayed to customers, accents included (e.g. "FÉCHO").
            table.string("code");
            // Lookup key, uppercased and accent-free (e.g. "FECHO"), so "fécho" and "FECHO" match.
            table.string("normalized_code").unique();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
