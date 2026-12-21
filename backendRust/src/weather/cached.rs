use std::sync::Arc;

use async_trait::async_trait;
use laravel::cache;
use laravel::time::ExactDuration;

use super::{WeatherProvider, WeatherSnapshot, WeatherUnavailable};

/// Decorator: remembers the weather of a location for a while, so that checks made close together
/// (FÉCHO then FECHOPAIR, a customer retrying…) call the provider once. Failures are never cached.
pub struct CachedWeatherProvider {
    inner: Arc<dyn WeatherProvider>,
    ttl: ExactDuration,
}

impl CachedWeatherProvider {
    pub fn new(inner: Arc<dyn WeatherProvider>, ttl: ExactDuration) -> Self {
        Self { inner, ttl }
    }
}

#[async_trait]
impl WeatherProvider for CachedWeatherProvider {
    async fn current(&self, latitude: f64, longitude: f64) -> Result<WeatherSnapshot, WeatherUnavailable> {
        // Rounded to ~10 m, so the same place always hits the same entry.
        let key = format!("weather:{latitude:.4},{longitude:.4}");

        // `remember` stores nothing when the provider fails, and hands its error back.
        cache::remember(&key, self.ttl, async || {
            Ok(self.inner.current(latitude, longitude).await?)
        })
        .await
        .map_err(|error| match error.downcast_ref::<WeatherUnavailable>() {
            Some(unavailable) => unavailable.clone(),
            // The cache store itself failed: without it, no weather either.
            None => WeatherUnavailable(format!("the weather cache failed: {error}")),
        })
    }
}
