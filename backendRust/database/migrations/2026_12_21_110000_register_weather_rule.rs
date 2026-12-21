use laravel::db::{self, Transaction};
use serde_json::json;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Written out rather than `WeatherRule::KEY`, so that changing the code later cannot
    // silently rewrite what this migration did.
    let key = "weather";
    let description = "Valable quand le soleil brille et que la température dépasse un seuil, \
                       à l'endroit configuré, au moment de la vérification.";
    // Only the technical default: the place and the threshold are each voucher's business.
    let data = json!({ "sunny_weather_codes": [0, 1] });

    db::query!(
        "INSERT INTO rules (id, key, description, data, created_at, updated_at)
         VALUES (uuidv7(), {key}, {description}, {data}, now(), now())
         ON CONFLICT (key) DO NOTHING"
    )
    .insert()
    .await?;

    Ok(())
}
