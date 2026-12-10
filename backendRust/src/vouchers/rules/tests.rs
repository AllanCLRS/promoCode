use std::sync::Mutex;

use laravel::validation::Validate;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{InvalidRuleConfiguration, Rule, RuleContext, RuleResult, check};

#[derive(Clone, Debug, PartialEq, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
struct SpyConfig {
    threshold: i64,
    #[validate(required)]
    codes: Vec<i64>,
    label: Option<String>,
}

/// Test double: passes, and remembers the configuration it was evaluated with.
#[derive(Default)]
struct SpyRule {
    evaluated_with: Mutex<Option<SpyConfig>>,
}

impl SpyRule {
    fn evaluated_with(&self) -> Option<SpyConfig> {
        self.evaluated_with.lock().unwrap().clone()
    }
}

impl Rule for SpyRule {
    const KEY: &'static str = "spy";
    const LABEL: &'static str = "Spy rule";
    type Config = SpyConfig;

    async fn evaluate(&self, _context: &RuleContext, config: SpyConfig) -> RuleResult {
        *self.evaluated_with.lock().unwrap() = Some(config);

        RuleResult::passed("ok")
    }
}

fn defaults() -> Value {
    json!({ "threshold": 25, "codes": [0, 1] })
}

async fn check_spy(
    defaults: Value,
    overrides: Option<Value>,
) -> (SpyRule, Result<RuleResult, InvalidRuleConfiguration>) {
    let rule = SpyRule::default();
    let context = RuleContext {
        now: "2026-12-10T12:00:00+00:00[UTC]".parse().unwrap(),
    };
    let result = check(&rule, &context, &defaults, overrides.as_ref()).await;

    (rule, result)
}

fn spy_config(threshold: i64, codes: &[i64]) -> Option<SpyConfig> {
    Some(SpyConfig {
        threshold,
        codes: codes.to_vec(),
        label: None,
    })
}

#[laravel::test]
async fn it_uses_the_rule_defaults_when_the_voucher_has_no_configuration() {
    for overrides in [None, Some(Value::Null)] {
        let (rule, _) = check_spy(defaults(), overrides).await;

        assert_eq!(rule.evaluated_with(), spy_config(25, &[0, 1]));
    }
}

#[laravel::test]
async fn it_lets_the_voucher_override_a_default_while_keeping_the_others() {
    let (rule, _) = check_spy(defaults(), Some(json!({ "threshold": 32 }))).await;

    assert_eq!(rule.evaluated_with(), spy_config(32, &[0, 1]));
}

#[laravel::test]
async fn it_replaces_a_default_list_entirely_instead_of_merging_it_item_by_item() {
    let (rule, _) = check_spy(defaults(), Some(json!({ "codes": [0] }))).await;

    assert_eq!(rule.evaluated_with(), spy_config(25, &[0]));
}

#[laravel::test]
async fn it_accepts_a_configuration_provided_by_the_voucher_only() {
    let (rule, _) = check_spy(json!({}), Some(json!({ "threshold": 10, "codes": [3] }))).await;

    assert_eq!(rule.evaluated_with(), spy_config(10, &[3]));
}

#[laravel::test]
async fn it_returns_the_result_of_the_evaluation() {
    let (_, result) = check_spy(defaults(), None).await;

    assert_eq!(result.unwrap(), RuleResult::passed("ok"));
}

#[laravel::test]
async fn it_refuses_an_invalid_configuration_without_evaluating_the_rule() {
    let cases = [
        ("wrong type", defaults(), json!({ "threshold": "hot" })),
        ("wrong list item type", defaults(), json!({ "codes": ["sunny"] })),
        ("list replaced by a map", defaults(), json!({ "codes": { "a": 1 } })),
        ("empty required list", defaults(), json!({ "codes": [] })),
        ("voucher configuration not an object", defaults(), json!([25])),
        (
            "rule data not an object",
            json!([25]),
            json!({ "threshold": 25, "codes": [0] }),
        ),
    ];

    for (case, defaults, overrides) in cases {
        let (rule, result) = check_spy(defaults, Some(overrides)).await;

        assert!(result.is_err(), "{case}");
        assert_eq!(rule.evaluated_with(), None, "{case}");
    }
}

#[laravel::test]
async fn it_refuses_a_configuration_missing_a_required_key() {
    let (_, result) = check_spy(json!({ "codes": [0] }), None).await;

    let error = result.unwrap_err();
    assert!(error.reason.contains("threshold"), "{error}");
}

#[laravel::test]
async fn it_refuses_unknown_keys_so_a_typo_cannot_silently_fall_back_to_a_default() {
    let (_, result) = check_spy(defaults(), Some(json!({ "treshold": 32 }))).await;

    let error = result.unwrap_err();
    assert!(error.reason.contains("unknown field `treshold`"), "{error}");
}

#[laravel::test]
async fn it_names_the_misconfigured_rule_in_the_error() {
    let (_, result) = check_spy(json!({}), None).await;

    let error = result.unwrap_err();
    assert_eq!(error.rule, "spy");
    assert!(
        error
            .to_string()
            .starts_with("Invalid configuration for the [spy] rule: "),
        "{error}"
    );
}
