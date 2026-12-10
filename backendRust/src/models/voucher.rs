use laravel::model::{BelongsToMany, Changes, Draft, Hooks, Joined, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Rule, VoucherRule};
use crate::vouchers::code_normalizer;

#[model(hooks)]
pub struct Voucher {
    /// A time-ordered UUIDv7, generated on create.
    pub id: Uuid,
    /// As displayed to customers, accents included (e.g. "FÉCHO").
    pub code: String,
    /// Lookup key derived from `code` on every write (e.g. "FECHO"): never set it yourself.
    pub normalized_code: String,
    #[default]
    pub is_active: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    /// Rules the voucher requires, all of which must pass.
    #[belongs_to_many]
    pub rules: BelongsToMany<Rule, VoucherRule>,
}

impl Voucher {
    /// The voucher's rules with their join rows, in the order they were attached.
    ///
    /// Ordered by join row id, a UUIDv7 that PostgreSQL makes strictly increasing within a connection.
    pub async fn attached_rules(&self) -> laravel::Result<Vec<Joined<Rule, VoucherRule>>> {
        self.rules()
            .joined()
            .query(|rules| rules.order_by(VoucherRule::id.asc()))
            .get()
            .await
    }
}

/// Setting the code always derives its lookup key, so the two can never drift apart.
impl Hooks for Voucher {
    async fn creating(voucher: &mut Draft<Self>) -> laravel::Result<()> {
        if let Some(code) = voucher.get(Voucher::code).cloned() {
            voucher.set(Voucher::code, code_normalizer::trim(&code).to_owned());
            voucher.set(Voucher::normalized_code, code_normalizer::normalize(&code));
        }

        Ok(())
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(Voucher::code) {
            self.code = code_normalizer::trim(&self.code).to_owned();
            self.normalized_code = code_normalizer::normalize(&self.code);
        }

        Ok(())
    }
}
