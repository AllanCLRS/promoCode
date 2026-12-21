use app::config::services::OpenMeteo;
use app::weather::{OpenMeteoWeatherProvider, WeatherProvider, WeatherSnapshot, WeatherUnavailable};
use laravel::http::client::{self, FakeHandler, HttpFake};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Fakes Open-Meteo, answering `current` merged into a sunny summer afternoon in Lyon.
fn fake_open_meteo(current: Value) -> HttpFake {
    let mut answer = json!({
        "time": "2027-07-02T14:15",
        "interval": 900,
        "temperature_2m": 27.4,
        "weather_code": 0,
        "is_day": 1,
    });
    answer
        .as_object_mut()
        .unwrap()
        .extend(current.as_object().unwrap().clone());

    fake_open_meteo_with(json!({ "current": answer }))
}

fn fake_open_meteo_with(response: impl Into<FakeHandler>) -> HttpFake {
    client::fake()
        .with("open-meteo.invalid/*", response)
        .prevent_stray_requests()
}

async fn lyon_weather() -> Result<WeatherSnapshot, WeatherUnavailable> {
    let config = laravel::config();
    let provider = OpenMeteoWeatherProvider::new(config.section::<OpenMeteo>());

    provider.current(45.764, 4.8357).await
}

#[laravel::test]
async fn it_is_the_weather_provider_of_the_container_behind_a_cache(_app: Application) {
    let http = fake_open_meteo(json!({}));
    let weather = laravel::resolve::<dyn WeatherProvider>().await.unwrap();

    weather.current(45.764, 4.8357).await.unwrap();
    weather.current(45.764, 4.8357).await.unwrap();

    http.assert_sent_count(1);
}

#[laravel::test]
async fn it_reads_the_current_weather(_app: Application) {
    let _http = fake_open_meteo(json!({}));

    let weather = lyon_weather().await.unwrap();

    assert_eq!(weather.temperature, 27.4);
    assert_eq!(weather.weather_code, 0);
    assert!(weather.is_day);
    assert_eq!(weather.observed_at.to_string(), "2027-07-02T14:15:00Z");
}

#[laravel::test]
async fn it_accepts_a_whole_number_temperature(_app: Application) {
    let _http = fake_open_meteo(json!({ "temperature_2m": 25 }));

    assert_eq!(lyon_weather().await.unwrap().temperature, 25.0);
}

#[laravel::test]
async fn it_reads_night_time(_app: Application) {
    let _http = fake_open_meteo(json!({ "is_day": 0 }));

    assert!(!lyon_weather().await.unwrap().is_day);
}

#[laravel::test]
async fn it_asks_for_the_current_temperature_weather_code_and_daylight_at_the_given_coordinates(_app: Application) {
    let http = fake_open_meteo(json!({}));

    lyon_weather().await.unwrap();

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let url = request.url().replace("%2C", ",");

        url.starts_with("https://open-meteo.invalid/v1/forecast?")
            && url.contains("latitude=45.764")
            && url.contains("longitude=4.8357")
            && url.contains("current=temperature_2m,weather_code,is_day")
    });
}

#[laravel::test]
async fn it_reports_the_weather_as_unavailable_when_open_meteo_fails(_app: Application) {
    let _http = fake_open_meteo_with(503_u16);

    assert!(lyon_weather().await.is_err());
}

#[laravel::test]
async fn it_reports_the_weather_as_unavailable_when_open_meteo_cannot_be_reached(_app: Application) {
    let _http = fake_open_meteo_with(client::failed_connection());

    assert!(lyon_weather().await.is_err());
}

#[laravel::test]
async fn it_reports_the_weather_as_unavailable_when_the_answer_is_not_what_we_expect(_app: Application) {
    let cases = [
        ("missing temperature", json!({ "temperature_2m": null })),
        ("temperature as text", json!({ "temperature_2m": "27.4" })),
        ("missing weather code", json!({ "weather_code": null })),
        ("unexpected daylight flag", json!({ "is_day": "yes" })),
        ("daylight flag out of range", json!({ "is_day": 2 })),
        ("unreadable time", json!({ "time": "yesterday" })),
    ];

    for (case, current) in cases {
        let _http = fake_open_meteo(current);

        let error = lyon_weather().await.unwrap_err();

        assert!(
            error.to_string().contains("unexpected Open-Meteo response"),
            "{case}: {error}"
        );
    }
}

#[laravel::test]
async fn it_reports_the_weather_as_unavailable_when_the_answer_has_no_current_block(_app: Application) {
    let _http = fake_open_meteo_with(json!({ "error": true, "reason": "Invalid coordinates" }));

    assert!(lyon_weather().await.is_err());
}
