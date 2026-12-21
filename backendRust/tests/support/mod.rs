//! Test doubles shared by the test files. Each file uses only some of them.
#![allow(dead_code)]

use std::future::Future;
use std::io::Write;
use std::sync::{Arc, Mutex};

use app::weather::{WeatherProvider, WeatherSnapshot, WeatherUnavailable};
use async_trait::async_trait;
use tracing::instrument::WithSubscriber;

/// Test double: answers with a given snapshot (or failure), and records the locations it is asked for.
pub struct FakeWeatherProvider {
    answer: Mutex<Result<WeatherSnapshot, WeatherUnavailable>>,
    requested: Mutex<Vec<(f64, f64)>>,
}

impl FakeWeatherProvider {
    /// A sunny day at `temperature` °C.
    pub fn returning(temperature: f64) -> Arc<Self> {
        Self::answering(Ok(snapshot(temperature, 0, true)))
    }

    pub fn returning_with(temperature: f64, weather_code: i64, is_day: bool) -> Arc<Self> {
        Self::answering(Ok(snapshot(temperature, weather_code, is_day)))
    }

    pub fn unavailable() -> Arc<Self> {
        Self::answering(Err(WeatherUnavailable("fake outage".into())))
    }

    fn answering(answer: Result<WeatherSnapshot, WeatherUnavailable>) -> Arc<Self> {
        Arc::new(Self {
            answer: Mutex::new(answer),
            requested: Mutex::default(),
        })
    }

    pub fn answer(&self, answer: Result<WeatherSnapshot, WeatherUnavailable>) {
        *self.answer.lock().unwrap() = answer;
    }

    pub fn requested(&self) -> Vec<(f64, f64)> {
        self.requested.lock().unwrap().clone()
    }
}

#[async_trait]
impl WeatherProvider for FakeWeatherProvider {
    async fn current(&self, latitude: f64, longitude: f64) -> Result<WeatherSnapshot, WeatherUnavailable> {
        self.requested.lock().unwrap().push((latitude, longitude));

        self.answer.lock().unwrap().clone()
    }
}

/// The weather observed on 2 July 2027 at 14:15 UTC.
pub fn snapshot(temperature: f64, weather_code: i64, is_day: bool) -> WeatherSnapshot {
    WeatherSnapshot {
        temperature,
        weather_code,
        is_day,
        observed_at: "2027-07-02T14:15:00Z".parse().unwrap(),
    }
}

/// The logs of what a future does, written to a buffer, to check what the application reports.
#[derive(Clone, Default)]
pub struct Logs(Arc<Mutex<Vec<u8>>>);

impl Write for Logs {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Logs {
    /// Runs `future`, recording the logs it writes.
    pub async fn record<F: Future>(&self, future: F) -> F::Output {
        let logs = self.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || logs.clone())
            .finish();

        future.with_subscriber(subscriber).await
    }

    pub fn lines(&self) -> Vec<String> {
        String::from_utf8(self.0.lock().unwrap().clone())
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}
