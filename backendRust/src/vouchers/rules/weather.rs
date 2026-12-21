use std::sync::Arc;

use laravel::validation::Validate;
use serde::Deserialize;

use super::{Rule, RuleContext, RuleResult};
use crate::weather::WeatherProvider;

/// Strict types: "25" in the configuration is a mistake, not a number.
#[derive(Debug, PartialEq, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct WeatherConfig {
    #[validate(between(-90, 90))]
    pub latitude: f64,
    #[validate(between(-180, 180))]
    pub longitude: f64,
    /// Shown to the customer.
    #[validate(required, max_length(100))]
    pub city: String,
    /// In °C, which the temperature must be strictly above.
    pub temperature_above: f64,
    /// WMO weather interpretation codes, from 0 (clear sky) to 99 (thunderstorm with hail).
    #[validate(required, min_items(1), distinct, each(between(0, 99)))]
    pub sunny_weather_codes: Vec<i64>,
}

/// Valid when it is sunny and warmer than a threshold at a given place, right now.
///
/// Configuration: {"latitude": 45.764, "longitude": 4.8357, "city": "Lyon",
/// "temperature_above": 25, "sunny_weather_codes": [0, 1]}
pub struct WeatherRule {
    weather: Arc<dyn WeatherProvider>,
}

impl WeatherRule {
    pub fn new(weather: Arc<dyn WeatherProvider>) -> Self {
        Self { weather }
    }
}

impl Rule for WeatherRule {
    const KEY: &'static str = "weather";
    const LABEL: &'static str = "Météo";
    type Config = WeatherConfig;

    async fn evaluate(&self, _context: &RuleContext, config: WeatherConfig) -> RuleResult {
        let city = &config.city;

        let weather = match self.weather.current(config.latitude, config.longitude).await {
            Ok(weather) => weather,
            Err(error) => {
                // Fail closed: no discount we cannot justify.
                tracing::warn!(city = %city, error = %error, "Weather unavailable for a voucher rule.");

                return RuleResult::failed(format!(
                    "La météo de {city} est indisponible pour le moment : réessayez dans quelques minutes."
                ));
            }
        };

        // A clear sky at night is not sunny.
        let sunny = weather.is_day && config.sunny_weather_codes.contains(&weather.weather_code);
        let warm = weather.temperature > config.temperature_above;

        let sky = if sunny {
            "sous le soleil"
        } else if !weather.is_day {
            "de nuit"
        } else {
            "sans soleil"
        };
        let observed = format!("À {city}, il fait {} {sky}", celsius(weather.temperature));

        if sunny && warm {
            RuleResult::passed(format!("{observed}."))
        } else {
            RuleResult::failed(format!(
                "{observed} : ce coupon demande du soleil et plus de {}.",
                celsius(config.temperature_above)
            ))
        }
    }
}

/// "27,5 °C", "18 °C": one decimal at most, rounded half away from zero, with a decimal comma.
fn celsius(temperature: f64) -> String {
    let rounded = (temperature * 10.0).round() / 10.0;

    format!("{} °C", rounded.to_string().replace('.', ","))
}
