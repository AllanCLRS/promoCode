mod support;

use std::sync::Arc;

use app::models::{Rule as RuleModel, Voucher, VoucherRule};
use app::vouchers::checker::VoucherChecker;
use app::vouchers::rules::weather::WeatherRule;
use app::vouchers::rules::{InvalidRuleConfiguration, Rule, RuleContext, RuleResult, check, configure};
use app::weather::WeatherProvider;
use laravel::model::{create, joined};
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use support::{FakeWeatherProvider, Logs};

/// FÉCHO's configuration: Lyon and 25 °C on the voucher, merged with `overrides`.
fn lyon(overrides: Value) -> Value {
    let mut configuration = json!({ "latitude": 45.764, "longitude": 4.8357, "city": "Lyon", "temperature_above": 25 });
    configuration
        .as_object_mut()
        .unwrap()
        .extend(overrides.as_object().unwrap().clone());

    configuration
}

/// Checks FÉCHO's configuration, over the rule's default sunny codes, on 2 July 2027 at 14:15 UTC.
async fn weather_check(
    weather: &Arc<FakeWeatherProvider>,
    overrides: Value,
) -> Result<RuleResult, InvalidRuleConfiguration> {
    let rule = WeatherRule::new(weather.clone());
    let context = RuleContext {
        now: "2027-07-02T14:15:00+00:00[UTC]".parse().unwrap(),
    };

    check(
        &rule,
        &context,
        &json!({ "sunny_weather_codes": [0, 1] }),
        Some(&lyon(overrides)),
    )
    .await
}

async fn passes(weather: &Arc<FakeWeatherProvider>) -> bool {
    weather_check(weather, json!({})).await.unwrap().passed
}

#[laravel::test]
async fn it_passes_when_it_is_sunny_and_warm_enough() {
    for (case, code) in [("clear sky", 0), ("mainly clear", 1)] {
        assert!(
            passes(&FakeWeatherProvider::returning_with(27.5, code, true)).await,
            "{case}"
        );
    }
}

#[laravel::test]
async fn it_fails_without_sun_however_warm_it_is() {
    for (case, code) in [
        ("partly cloudy", 2),
        ("overcast", 3),
        ("rain", 61),
        ("thunderstorm", 95),
    ] {
        assert!(
            !passes(&FakeWeatherProvider::returning_with(32.0, code, true)).await,
            "{case}"
        );
    }
}

#[laravel::test]
async fn it_fails_at_night_even_under_a_clear_sky() {
    assert!(!passes(&FakeWeatherProvider::returning_with(27.5, 0, false)).await);
}

#[laravel::test]
async fn it_requires_a_temperature_strictly_above_the_threshold() {
    for (case, temperature, expected) in [
        ("exactly 25 °C", 25.0, false),
        ("25.1 °C", 25.1, true),
        ("sunny but cold", 12.0, false),
    ] {
        assert_eq!(
            passes(&FakeWeatherProvider::returning(temperature)).await,
            expected,
            "{case}"
        );
    }
}

#[laravel::test]
async fn it_asks_for_the_weather_at_the_configured_place() {
    let weather = FakeWeatherProvider::returning(27.5);

    weather_check(&weather, json!({})).await.unwrap();

    assert_eq!(weather.requested(), [(45.764, 4.8357)]);
}

#[laravel::test]
async fn it_tells_the_customer_what_the_weather_is() {
    let cases = [
        (
            "sunny and warm",
            FakeWeatherProvider::returning(27.46),
            "À Lyon, il fait 27,5 °C sous le soleil.",
        ),
        (
            "too cold",
            FakeWeatherProvider::returning(18.0),
            "À Lyon, il fait 18 °C sous le soleil : ce coupon demande du soleil et plus de 25 °C.",
        ),
        (
            "no sun",
            FakeWeatherProvider::returning_with(27.5, 3, true),
            "À Lyon, il fait 27,5 °C sans soleil : ce coupon demande du soleil et plus de 25 °C.",
        ),
        (
            "night",
            FakeWeatherProvider::returning_with(26.0, 0, false),
            "À Lyon, il fait 26 °C de nuit : ce coupon demande du soleil et plus de 25 °C.",
        ),
        (
            "negative",
            FakeWeatherProvider::returning_with(-2.3, 71, true),
            "À Lyon, il fait -2,3 °C sans soleil : ce coupon demande du soleil et plus de 25 °C.",
        ),
    ];

    for (case, weather, message) in cases {
        assert_eq!(
            weather_check(&weather, json!({})).await.unwrap().message,
            message,
            "{case}"
        );
    }
}

#[laravel::test]
async fn it_shows_a_decimal_threshold_like_a_temperature() {
    let result = weather_check(
        &FakeWeatherProvider::returning(18.0),
        json!({ "temperature_above": 22.5 }),
    )
    .await;

    assert!(result.unwrap().message.ends_with("plus de 22,5 °C."));
}

#[laravel::test]
async fn it_fails_closed_when_the_weather_is_unavailable() {
    let logs = Logs::default();

    let result = logs
        .record(weather_check(&FakeWeatherProvider::unavailable(), json!({})))
        .await
        .unwrap();

    assert!(!result.passed);
    assert_eq!(
        result.message,
        "La météo de Lyon est indisponible pour le moment : réessayez dans quelques minutes."
    );
    let lines = logs.lines();
    assert_eq!(lines.len(), 1, "{lines:#?}");
    for expected in [
        "WARN",
        "Weather unavailable for a voucher rule.",
        "city=Lyon",
        "fake outage",
    ] {
        assert!(lines[0].contains(expected), "{expected} not in {}", lines[0]);
    }
}

#[laravel::test]
async fn it_lets_a_voucher_replace_the_sunny_codes_entirely() {
    let partly_cloudy = FakeWeatherProvider::returning_with(27.5, 2, true);
    let clear = FakeWeatherProvider::returning_with(27.5, 0, true);

    assert!(
        weather_check(&partly_cloudy, json!({ "sunny_weather_codes": [0, 1, 2] }))
            .await
            .unwrap()
            .passed
    );
    assert!(
        weather_check(&partly_cloudy, json!({ "sunny_weather_codes": [2] }))
            .await
            .unwrap()
            .passed
    );
    assert!(
        !weather_check(&clear, json!({ "sunny_weather_codes": [2] }))
            .await
            .unwrap()
            .passed
    );
}

#[laravel::test]
async fn it_refuses_an_invalid_configuration_before_asking_for_the_weather() {
    let cases = [
        ("latitude out of range", json!({ "latitude": 91 }), "latitude"),
        ("longitude out of range", json!({ "longitude": -181 }), "longitude"),
        ("latitude as a string", json!({ "latitude": "45.764" }), "latitude"),
        (
            "temperature as a string",
            json!({ "temperature_above": "25" }),
            "temperature_above",
        ),
        ("no city", json!({ "city": "" }), "city"),
        ("city too long", json!({ "city": "L".repeat(101) }), "city"),
        (
            "no sunny code",
            json!({ "sunny_weather_codes": [] }),
            "sunny_weather_codes",
        ),
        (
            "sunny codes as a map",
            json!({ "sunny_weather_codes": { "clear": 0 } }),
            "sunny_weather_codes",
        ),
        (
            "unknown weather code",
            json!({ "sunny_weather_codes": [0, 150] }),
            "sunny_weather_codes.1",
        ),
        (
            "weather code as a string",
            json!({ "sunny_weather_codes": ["0"] }),
            "sunny_weather_codes",
        ),
        (
            "duplicate weather code",
            json!({ "sunny_weather_codes": [0, 0] }),
            "sunny_weather_codes",
        ),
        ("typo in a key", json!({ "temprature_above": 25 }), "temprature_above"),
    ];

    for (case, overrides, field) in cases {
        let weather = FakeWeatherProvider::returning(27.5);

        let error = weather_check(&weather, overrides).await.unwrap_err();

        assert!(error.reason.contains(field), "{case}: {error}");
        assert!(weather.requested().is_empty(), "{case}");
    }
}

#[laravel::test]
async fn it_requires_the_place_and_the_threshold_which_have_no_default() {
    let error = configure::<WeatherRule>(&json!({ "sunny_weather_codes": [0, 1] }), None)
        .await
        .unwrap_err();

    assert!(error.reason.contains("latitude"), "{error}");
}

#[laravel::test]
async fn it_gets_its_weather_provider_from_the_container(app: Application) {
    let weather = FakeWeatherProvider::returning(27.5);
    app.swap_as(weather.clone() as Arc<dyn WeatherProvider>);
    let rule = RuleModel::query()
        .filter(RuleModel::key.eq("weather"))
        .first()
        .await
        .unwrap()
        .unwrap();
    let voucher = create!(Voucher { code: "FECHO" }).await.unwrap();
    voucher
        .rules()
        .attach((
            &rule,
            joined!(VoucherRule {
                configuration: Some(lyon(json!({})))
            }),
        ))
        .await
        .unwrap();

    let checker = laravel::resolve::<VoucherChecker>().await.unwrap();
    let result = checker.check("FECHO").await.unwrap().unwrap();

    assert!(result.is_valid());
    assert_eq!(weather.requested(), [(45.764, 4.8357)]);
}

#[test]
fn it_identifies_itself_for_the_api() {
    assert_eq!((WeatherRule::KEY, WeatherRule::LABEL), ("weather", "Météo"));
}
