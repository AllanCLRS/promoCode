//! Rule types are reference data, needed in every environment: they ship as migrations,
//! alongside their code. Vouchers are not, and live in seeders.

use laravel::db::{self, Transaction};
use serde_json::json;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Written out rather than `EvenDayRule::KEY`, so that changing the code later cannot
    // silently rewrite what this migration did.
    let key = "even_day";
    let description = "Valable les jours pairs du mois (2, 4, 6…), dans le fuseau horaire configuré.";
    let data = json!({ "timezone": "Europe/Paris" });

    db::query!(
        "INSERT INTO rules (id, key, description, data, created_at, updated_at)
         VALUES (uuidv7(), {key}, {description}, {data}, now(), now())
         ON CONFLICT (key) DO NOTHING"
    )
    .insert()
    .await?;

    Ok(())
}
