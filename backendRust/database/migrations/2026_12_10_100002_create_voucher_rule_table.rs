//! A rule applied to a voucher. Each row is an instance with its own
//! configuration, which overrides the rule's `data` key by key.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("voucher_rule", |table| {
            table.id();
            // Indexed explicitly: PostgreSQL does not index foreign keys, and rules are always loaded per voucher.
            table.foreign_id("voucher_id").index().constrained().cascade_on_delete();
            // A rule type still used by a voucher cannot be deleted.
            table.foreign_id("rule_id").constrained().restrict_on_delete();
            table.jsonb("configuration").nullable();
            table.timestamps();
        })
        .await
}
