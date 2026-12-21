use std::sync::{Arc, Mutex};

use app::config::services::OpenMeteo;
use app::weather::{CachedWeatherProvider, WeatherProvider, WeatherSnapshot, WeatherUnavailable};
use async_trait::async_trait;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;

/// Test double: answers with a given snapshot (or failure), and records the locations it is asked for.
struct FakeWeatherProvider {
    answer: Mutex<Result<WeatherSnapshot, WeatherUnavailable>>,
    requested: Mutex<Vec<(f64, f64)>>,
}

impl FakeWeatherProvider {
    fn returning(temperature: f64) -> Arc<Self> {
        Arc::new(Self {
            answer: Mutex::new(Ok(snapshot(temperature))),
            requested: Mutex::default(),
        })
    }

    fn answer(&self, answer: Result<WeatherSnapshot, WeatherUnavailable>) {
        *self.answer.lock().unwrap() = answer;
    }

    fn requested(&self) -> Vec<(f64, f64)> {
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

fn snapshot(temperature: f64) -> WeatherSnapshot {
    WeatherSnapshot {
        temperature,
        weather_code: 0,
        is_day: true,
        observed_at: "2027-07-02T14:15:00Z".parse().unwrap(),
    }
}

fn at(time: &str) -> ZonedDateTime {
    format!("{time}+00:00[UTC]").parse().unwrap()
}

/// The fake behind the cache, with the configured lifetime (10 minutes), at 14:00.
fn cached(app: &Application) -> (Arc<FakeWeatherProvider>, CachedWeatherProvider) {
    app.travel_to(at("2027-07-02T14:00:00"));
    let inner = FakeWeatherProvider::returning(27.4);
    let ttl = laravel::config().section::<OpenMeteo>().cache_ttl;

    (inner.clone(), CachedWeatherProvider::new(inner, ttl))
}

#[laravel::test]
async fn it_asks_the_provider_once_for_the_same_location_within_the_cache_lifetime(app: Application) {
    let (inner, weather) = cached(&app);

    let first = weather.current(45.764, 4.8357).await.unwrap();
    app.travel_to(at("2027-07-02T14:09:59"));
    let second = weather.current(45.764, 4.8357).await.unwrap();

    assert_eq!(inner.requested().len(), 1);
    assert_eq!(second, first);
}

#[laravel::test]
async fn it_gives_back_the_same_weather_from_the_cache(app: Application) {
    let (_, weather) = cached(&app);

    weather.current(45.764, 4.8357).await.unwrap();
    let cached = weather.current(45.764, 4.8357).await.unwrap();

    assert_eq!(cached, snapshot(27.4));
}

#[laravel::test]
async fn it_asks_the_provider_again_once_the_cache_has_expired(app: Application) {
    let (inner, weather) = cached(&app);

    weather.current(45.764, 4.8357).await.unwrap();
    app.travel_to(at("2027-07-02T14:10:01"));
    weather.current(45.764, 4.8357).await.unwrap();

    assert_eq!(inner.requested().len(), 2);
}

#[laravel::test]
async fn it_caches_each_location_separately(app: Application) {
    let (inner, weather) = cached(&app);

    weather.current(45.764, 4.8357).await.unwrap();
    weather.current(43.2965, 5.3698).await.unwrap();

    assert_eq!(inner.requested(), [(45.764, 4.8357), (43.2965, 5.3698)]);
}

#[laravel::test]
async fn it_treats_coordinates_closer_than_about_10_m_as_the_same_location(app: Application) {
    let (inner, weather) = cached(&app);

    weather.current(45.764, 4.8357).await.unwrap();
    weather.current(45.764001, 4.835702).await.unwrap();

    assert_eq!(inner.requested().len(), 1);
}

#[laravel::test]
async fn it_never_caches_a_failure(app: Application) {
    let (inner, weather) = cached(&app);
    inner.answer(Err(WeatherUnavailable("outage".into())));

    let error = weather.current(45.764, 4.8357).await.unwrap_err();
    assert_eq!(error.0, "outage");

    inner.answer(Ok(snapshot(27.4)));

    assert_eq!(weather.current(45.764, 4.8357).await.unwrap().temperature, 27.4);
    assert_eq!(inner.requested().len(), 2);
}
