use laravel::model::join_row;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// A rule applied to a voucher: an instance with its own id and configuration.
///
/// `configuration` overrides the rule's `data` key by key.
#[join_row(table = "voucher_rule")]
pub struct VoucherRule {
    /// A UUIDv7 that PostgreSQL generates when the rule is attached.
    #[default]
    pub id: Uuid,
    pub configuration: Option<serde_json::Value>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
