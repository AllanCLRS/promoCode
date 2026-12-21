//! The current weather, behind a contract so that rules never depend on a specific API.

use async_trait::async_trait;
use laravel::time::Timestamp;

mod open_meteo;

pub use open_meteo::OpenMeteoWeatherProvider;

/// Current weather at a location.
#[derive(Clone, Debug, PartialEq)]
pub struct WeatherSnapshot {
    /// In °C.
    pub temperature: f64,
    /// WMO weather interpretation code (0 = clear sky, 1 = mainly clear…).
    pub weather_code: i64,
    pub is_day: bool,
    pub observed_at: Timestamp,
}

/// The current weather could not be obtained: network error, provider down, unexpected answer.
#[derive(Debug, thiserror::Error)]
#[error("Weather unavailable: {0}")]
pub struct WeatherUnavailable(pub String);

/// A source of current weather.
#[async_trait]
pub trait WeatherProvider: Send + Sync {
    async fn current(&self, latitude: f64, longitude: f64) -> Result<WeatherSnapshot, WeatherUnavailable>;
}
