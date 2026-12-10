//! Catalog of rule types: one row per kind of condition a voucher can require.
//! `key` names the rule's implementation in the code; `data` holds the default
//! values used when a voucher does not override them.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rules", |table| {
            table.uuid("id").primary();
            table.string("key").unique();
            table.text("description").nullable();
            table.jsonb("data").default("{}");
            table.timestamps();
        })
        .await
}
