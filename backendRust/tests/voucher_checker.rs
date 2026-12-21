use std::io::Write;
use std::sync::{Arc, Mutex};

use app::models::{Rule as RuleModel, Voucher, VoucherRule};
use app::vouchers::checker::{UNAVAILABLE_MESSAGE, VoucherCheckResult, VoucherChecker};
use app::vouchers::registry::RuleRegistry;
use app::vouchers::rules::{Rule, RuleContext, RuleResult};
use laravel::model::{create, joined};
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use laravel::validation::Validate;
use serde::Deserialize;
use serde_json::{Value, json};
use tracing::instrument::WithSubscriber;

#[derive(Deserialize, Validate)]
#[serde(deny_unknown_fields)]
struct StubConfig {
    passes: bool,
}

/// Test double whose outcome is set by its configuration: {"passes": true|false}.
#[derive(Clone, Default)]
struct StubRule {
    last_context: Arc<Mutex<Option<RuleContext>>>,
}

impl Rule for StubRule {
    const KEY: &'static str = "stub";
    const LABEL: &'static str = "Stub rule";
    type Config = StubConfig;

    async fn evaluate(&self, context: &RuleContext, config: StubConfig) -> RuleResult {
        *self.last_context.lock().unwrap() = Some(context.clone());

        if config.passes {
            RuleResult::passed("stub passed")
        } else {
            RuleResult::failed("stub failed")
        }
    }
}

fn checker(stub: &StubRule) -> VoucherChecker {
    VoucherChecker::new(RuleRegistry::default().with(stub.clone()))
}

/// A voucher with one stub rule per configuration, in order.
async fn voucher_with_stubs(code: &str, configurations: &[Value]) -> Voucher {
    let stub = create!(RuleModel { key: "stub" }).await.unwrap();
    let voucher = create!(Voucher { code }).await.unwrap();

    for configuration in configurations {
        voucher
            .rules()
            .attach((
                &stub,
                joined!(VoucherRule {
                    configuration: Some(configuration.clone()),
                }),
            ))
            .await
            .unwrap();
    }

    voucher
}

fn summarize(result: &VoucherCheckResult) -> Vec<(&str, bool, &str)> {
    result
        .checks
        .iter()
        .map(|check| (check.key, check.result.passed, check.result.message.as_str()))
        .collect()
}

/// Logs written to a buffer, to check what the application reports.
#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);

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
    /// Checks `code` while recording the logs.
    async fn check(&self, checker: &VoucherChecker, code: &str) -> VoucherCheckResult {
        let logs = self.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || logs.clone())
            .finish();

        checker.check(code).with_subscriber(subscriber).await.unwrap().unwrap()
    }

    fn lines(&self) -> Vec<String> {
        String::from_utf8(self.0.lock().unwrap().clone())
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

#[laravel::test]
async fn it_accepts_a_voucher_whose_rules_all_pass(_app: Application) {
    voucher_with_stubs("DOUBLE", &[json!({ "passes": true }), json!({ "passes": true })]).await;

    let result = checker(&StubRule::default()).check("DOUBLE").await.unwrap().unwrap();

    assert!(result.is_valid());
    assert_eq!(
        summarize(&result),
        [("stub", true, "stub passed"), ("stub", true, "stub passed")]
    );
}

#[laravel::test]
async fn it_rejects_a_voucher_when_one_rule_fails_and_still_evaluates_every_rule(_app: Application) {
    voucher_with_stubs("HALF", &[json!({ "passes": false }), json!({ "passes": true })]).await;

    let result = checker(&StubRule::default()).check("HALF").await.unwrap().unwrap();

    assert!(!result.is_valid());
    assert_eq!(
        summarize(&result),
        [("stub", false, "stub failed"), ("stub", true, "stub passed")]
    );
}

#[laravel::test]
async fn it_finds_a_voucher_whatever_the_case_accents_or_surrounding_spaces(_app: Application) {
    voucher_with_stubs("FÉCHO", &[json!({ "passes": true })]).await;

    let result = checker(&StubRule::default()).check("  fecho ").await.unwrap().unwrap();

    assert_eq!(result.code, "FÉCHO");
    assert!(result.is_valid());
}

#[laravel::test]
async fn it_accepts_a_voucher_without_rules(_app: Application) {
    create!(Voucher { code: "FREE" }).await.unwrap();

    let result = checker(&StubRule::default()).check("FREE").await.unwrap().unwrap();

    assert!(result.is_valid());
    assert!(result.checks.is_empty());
}

#[laravel::test]
async fn it_reports_an_unknown_code_as_not_found(_app: Application) {
    assert!(checker(&StubRule::default()).check("NOPE").await.unwrap().is_none());
}

#[laravel::test]
async fn it_reports_an_inactive_voucher_as_not_found(_app: Application) {
    create!(Voucher {
        code: "OLD",
        is_active: false,
    })
    .await
    .unwrap();

    assert!(checker(&StubRule::default()).check("OLD").await.unwrap().is_none());
}

#[laravel::test]
async fn it_gives_every_rule_the_moment_of_the_check(app: Application) {
    let moment: ZonedDateTime = "2027-01-02T10:30:00+00:00[UTC]".parse().unwrap();
    app.travel_to(moment.clone());
    let stub = StubRule::default();
    voucher_with_stubs("TIMED", &[json!({ "passes": true })]).await;

    let result = checker(&stub).check("TIMED").await.unwrap().unwrap();

    let seen = stub
        .last_context
        .lock()
        .unwrap()
        .clone()
        .expect("the stub was evaluated");
    assert_eq!(seen.now.timestamp(), moment.timestamp());
    assert_eq!(result.checked_at.timestamp(), moment.timestamp());
}

#[laravel::test]
async fn it_fails_closed_on_a_misconfigured_rule_keeps_checking_the_others_and_logs_the_error(_app: Application) {
    voucher_with_stubs("BROKEN", &[json!({ "passes": "maybe" }), json!({ "passes": true })]).await;
    let logs = Logs::default();

    let result = logs.check(&checker(&StubRule::default()), "BROKEN").await;

    assert!(!result.is_valid());
    assert_eq!(
        summarize(&result),
        [("stub", false, UNAVAILABLE_MESSAGE), ("stub", true, "stub passed")]
    );
    let lines = logs.lines();
    assert_eq!(lines.len(), 1, "{lines:#?}");
    for expected in [
        "ERROR",
        "Misconfigured voucher rule.",
        "voucher=BROKEN",
        "rule=stub",
        "passes: invalid type",
    ] {
        assert!(lines[0].contains(expected), "{expected} not in {}", lines[0]);
    }
}

#[laravel::test]
async fn it_fails_closed_on_a_rule_the_code_does_not_have(_app: Application) {
    let ghost = create!(RuleModel { key: "ghost" }).await.unwrap();
    let voucher = create!(Voucher { code: "GHOST" }).await.unwrap();
    voucher.rules().attach(&ghost).await.unwrap();
    let logs = Logs::default();

    let result = logs.check(&checker(&StubRule::default()), "GHOST").await;

    assert!(!result.is_valid());
    assert_eq!(
        (
            result.checks[0].key,
            result.checks[0].label,
            result.checks[0].result.message.as_str()
        ),
        ("unavailable", "Condition", UNAVAILABLE_MESSAGE)
    );
    let lines = logs.lines();
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(lines[0].contains("rule=ghost"), "{}", lines[0]);
}
