use async_trait::async_trait;
use laravel::http::client;
use laravel::time::{ExactDuration, civil};
use serde::Deserialize;
use serde_json::json;

use super::{WeatherProvider, WeatherSnapshot, WeatherUnavailable};
use crate::config::services::OpenMeteo;

/// Current weather from Open-Meteo.
///
/// See <https://open-meteo.com/en/docs>.
pub struct OpenMeteoWeatherProvider {
    url: String,
    timeout: ExactDuration,
}

impl OpenMeteoWeatherProvider {
    pub fn new(config: &OpenMeteo) -> Self {
        Self {
            url: config.url.clone(),
            timeout: config.timeout,
        }
    }
}

/// The part of the answer we read. Never trust a third-party payload: a missing or mistyped field
/// (a temperature as text, a daylight flag other than 0 or 1…) means no reliable weather.
#[derive(Deserialize)]
struct Answer {
    current: Current,
}

#[derive(Deserialize)]
struct Current {
    time: String,
    temperature_2m: f64,
    weather_code: i64,
    is_day: u8,
}

#[async_trait]
impl WeatherProvider for OpenMeteoWeatherProvider {
    async fn current(&self, latitude: f64, longitude: f64) -> Result<WeatherSnapshot, WeatherUnavailable> {
        let response = client::get(&self.url)
            .query(json!({
                "latitude": latitude,
                "longitude": longitude,
                "current": "temperature_2m,weather_code,is_day",
            }))
            .timeout(self.timeout)
            .ensure_successful()
            .await
            .map_err(|error| WeatherUnavailable(error.to_string()))?;

        let unexpected = |reason: String| WeatherUnavailable(format!("unexpected Open-Meteo response: {reason}"));
        let Answer { current } = response.json().map_err(|error| unexpected(error.to_string()))?;
        let is_day = match current.is_day {
            0 => false,
            1 => true,
            other => return Err(unexpected(format!("is_day is {other}"))),
        };
        // Without a timezone parameter, Open-Meteo answers in GMT.
        let observed_at = current
            .time
            .parse::<civil::DateTime>()
            .and_then(|time| time.in_tz("UTC"))
            .map_err(|error| unexpected(error.to_string()))?
            .timestamp();

        Ok(WeatherSnapshot {
            temperature: current.temperature_2m,
            weather_code: current.weather_code,
            is_day,
            observed_at,
        })
    }
}
