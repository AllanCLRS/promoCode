use laravel::validation::Validate;
use serde::Deserialize;

use super::{Rule, RuleContext, RuleResult};
use crate::vouchers::checker::UNAVAILABLE_MESSAGE;

const MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

#[derive(Debug, PartialEq, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct EvenDayConfig {
    /// An IANA name, such as "Europe/Paris".
    #[validate(required, timezone)]
    pub timezone: String,
}

/// Valid on even days of the month (2, 4, 6…), in the configured timezone.
///
/// Configuration: {"timezone": "Europe/Paris"}
pub struct EvenDayRule;

impl Rule for EvenDayRule {
    const KEY: &'static str = "even_day";
    const LABEL: &'static str = "Jour pair";
    type Config = EvenDayConfig;

    async fn evaluate(&self, context: &RuleContext, config: EvenDayConfig) -> RuleResult {
        // The app runs in UTC: around midnight, the day depends on where the customer is.
        let Ok(today) = context.now.in_tz(&config.timezone) else {
            // Unreachable: the `timezone` validation accepts only names the clock knows.
            return RuleResult::failed(UNAVAILABLE_MESSAGE);
        };
        let date = format!(
            "{} {}",
            today.day(),
            MONTHS[usize::from(today.month().unsigned_abs()) - 1]
        );

        if today.day() % 2 == 0 {
            RuleResult::passed(format!("Nous sommes le {date}, un jour pair."))
        } else {
            RuleResult::failed(format!(
                "Nous sommes le {date} : ce coupon n'est valable que les jours pairs."
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{EvenDayConfig, EvenDayRule};
    use crate::vouchers::rules::{InvalidRuleConfiguration, Rule, RuleContext, RuleResult, check, configure};

    async fn even_day_at(utc: &str, timezone: &str) -> Result<RuleResult, InvalidRuleConfiguration> {
        let context = RuleContext {
            now: format!("{utc}+00:00[UTC]").parse().unwrap(),
        };

        check(&EvenDayRule, &context, &json!({ "timezone": timezone }), None).await
    }

    async fn passes_at(utc: &str, timezone: &str) -> bool {
        even_day_at(utc, timezone).await.unwrap().passed
    }

    #[laravel::test]
    async fn it_passes_on_even_days_and_fails_on_odd_days() {
        let cases = [
            ("2 January", "2027-01-02T12:00:00", true),
            ("3 January", "2027-01-03T12:00:00", false),
            ("28 February", "2027-02-28T12:00:00", true),
            ("31 January", "2027-01-31T12:00:00", false),
            (
                "1 February, right after the 31st: two odd days in a row",
                "2027-02-01T12:00:00",
                false,
            ),
        ];

        for (case, utc, passes) in cases {
            assert_eq!(passes_at(utc, "Europe/Paris").await, passes, "{case}");
        }
    }

    #[laravel::test]
    async fn it_takes_the_day_in_the_configured_timezone_not_in_utc() {
        // 23:30 UTC on the 2nd is already 00:30 on the 3rd in Paris (UTC+1 in winter).
        assert!(!passes_at("2027-01-02T23:30:00", "Europe/Paris").await);
        assert!(passes_at("2027-01-02T23:30:00", "UTC").await);
    }

    #[laravel::test]
    async fn it_follows_daylight_saving_time() {
        // 22:30 UTC on 2 July is 00:30 on the 3rd in Paris (UTC+2 in summer).
        assert!(!passes_at("2027-07-02T22:30:00", "Europe/Paris").await);
    }

    #[laravel::test]
    async fn it_tells_the_customer_which_day_it_is() {
        assert_eq!(
            even_day_at("2027-01-02T12:00:00", "Europe/Paris")
                .await
                .unwrap()
                .message,
            "Nous sommes le 2 janvier, un jour pair."
        );
        assert_eq!(
            even_day_at("2027-01-03T12:00:00", "Europe/Paris")
                .await
                .unwrap()
                .message,
            "Nous sommes le 3 janvier : ce coupon n'est valable que les jours pairs."
        );
        assert_eq!(
            even_day_at("2027-08-15T12:00:00", "Europe/Paris")
                .await
                .unwrap()
                .message,
            "Nous sommes le 15 août : ce coupon n'est valable que les jours pairs."
        );
    }

    #[laravel::test]
    async fn it_refuses_an_unknown_timezone() {
        let error = even_day_at("2027-01-02T12:00:00", "Mars/Olympus_Mons")
            .await
            .unwrap_err();

        assert!(error.reason.contains("timezone"), "{error}");
    }

    #[laravel::test]
    async fn it_refuses_unknown_keys() {
        let error = configure::<EvenDayRule>(&json!({ "timezone": "UTC", "timzone": "UTC" }), None)
            .await
            .unwrap_err();

        assert!(error.reason.contains("unknown field `timzone`"), "{error}");
    }

    #[laravel::test]
    async fn it_lets_a_voucher_override_the_timezone() {
        let config = configure::<EvenDayRule>(
            &json!({ "timezone": "Europe/Paris" }),
            Some(&json!({ "timezone": "UTC" })),
        )
        .await
        .unwrap();

        assert_eq!(config, EvenDayConfig { timezone: "UTC".into() });
    }

    #[test]
    fn it_identifies_itself_for_the_api() {
        assert_eq!((EvenDayRule::KEY, EvenDayRule::LABEL), ("even_day", "Jour pair"));
    }
}
