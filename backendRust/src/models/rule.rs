use laravel::model::{BelongsToMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Voucher, VoucherRule};

/// A rule type of the catalog, one per `key`.
///
/// `data` only holds technical defaults, each key of which a voucher may override.
#[model]
pub struct Rule {
    /// A time-ordered UUIDv7, generated on create.
    pub id: Uuid,
    pub key: String,
    pub description: Option<String>,
    #[default]
    pub data: serde_json::Value,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to_many]
    pub vouchers: BelongsToMany<Voucher, VoucherRule>,
}
