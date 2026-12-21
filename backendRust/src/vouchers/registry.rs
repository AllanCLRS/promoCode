//! Turns a `rules.key` value into the rule that implements it.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use serde_json::Value;

use crate::weather::WeatherProvider;

use super::rules::even_day::EvenDayRule;
use super::rules::weather::WeatherRule;
use super::rules::{self, InvalidRuleConfiguration, Rule, RuleContext, RuleResult};

type CheckFuture<'a> = Pin<Box<dyn Future<Output = Result<RuleResult, InvalidRuleConfiguration>> + Send + 'a>>;

/// Any [`Rule`], whatever its configuration type: what the registry hands out.
///
/// Implemented for every rule, and only through [`rules::check`], so a rule found by its key is still
/// never evaluated with an unvalidated configuration.
pub trait CheckRule: Send + Sync {
    fn key(&self) -> &'static str;

    fn label(&self) -> &'static str;

    /// See [`rules::check`].
    fn check<'a>(
        &'a self,
        context: &'a RuleContext,
        defaults: &'a Value,
        overrides: Option<&'a Value>,
    ) -> CheckFuture<'a>;
}

impl<R: Rule> CheckRule for R {
    fn key(&self) -> &'static str {
        R::KEY
    }

    fn label(&self) -> &'static str {
        R::LABEL
    }

    fn check<'a>(
        &'a self,
        context: &'a RuleContext,
        defaults: &'a Value,
        overrides: Option<&'a Value>,
    ) -> CheckFuture<'a> {
        Box::pin(rules::check(self, context, defaults, overrides))
    }
}

/// The rules the application knows, by key.
///
/// Only registered rules can be built from a database value, never arbitrary code.
#[derive(Default)]
pub struct RuleRegistry {
    rules: HashMap<&'static str, Box<dyn CheckRule>>,
}

impl RuleRegistry {
    /// Every rule of the code: what the application checks vouchers with.
    pub fn catalog(weather: Arc<dyn WeatherProvider>) -> Self {
        Self::default().with(EvenDayRule).with(WeatherRule::new(weather))
    }

    /// Registers `rule` under its key.
    ///
    /// # Panics
    ///
    /// When another rule already has the key: a programming error, caught as soon as the registry is built.
    #[must_use]
    pub fn with<R: Rule>(mut self, rule: R) -> Self {
        let previous = self.rules.insert(R::KEY, Box::new(rule));
        assert!(
            previous.is_none(),
            "two rules are registered under the key [{}]",
            R::KEY
        );

        self
    }

    /// The rule registered under `key`, or `None` when the `rules` table names a rule the code does not have.
    pub fn get(&self, key: &str) -> Option<&dyn CheckRule> {
        self.rules.get(key).map(Box::as_ref)
    }
}

#[cfg(test)]
mod tests {
    use laravel::validation::Validate;
    use serde::Deserialize;
    use serde_json::json;

    use super::RuleRegistry;
    use crate::vouchers::rules::{Rule, RuleContext, RuleResult};

    #[derive(Deserialize, Validate)]
    #[serde(deny_unknown_fields)]
    struct EchoConfig {
        message: String,
    }

    /// Test double: passes with the message of its configuration.
    struct EchoRule;

    impl Rule for EchoRule {
        const KEY: &'static str = "echo";
        const LABEL: &'static str = "Echo rule";
        type Config = EchoConfig;

        async fn evaluate(&self, _context: &RuleContext, config: EchoConfig) -> RuleResult {
            RuleResult::passed(config.message)
        }
    }

    fn context() -> RuleContext {
        RuleContext {
            now: "2026-12-10T12:00:00+00:00[UTC]".parse().unwrap(),
        }
    }

    #[test]
    fn it_finds_a_rule_by_its_key() {
        let registry = RuleRegistry::default().with(EchoRule);

        let rule = registry.get("echo").expect("the echo rule");

        assert_eq!((rule.key(), rule.label()), ("echo", "Echo rule"));
    }

    #[test]
    fn it_finds_nothing_for_a_key_the_code_does_not_have() {
        let registry = RuleRegistry::default().with(EchoRule);

        assert!(registry.get("ghost").is_none());
        assert!(registry.get("Echo").is_none());
    }

    #[test]
    #[should_panic(expected = "two rules are registered under the key [echo]")]
    fn it_refuses_two_rules_with_the_same_key() {
        let _ = RuleRegistry::default().with(EchoRule).with(EchoRule);
    }

    #[laravel::test]
    async fn it_checks_a_registered_rule_with_its_configuration() {
        let registry = RuleRegistry::default().with(EchoRule);
        let rule = registry.get("echo").unwrap();

        let result = rule.check(&context(), &json!({ "message": "hi" }), None).await;

        assert_eq!(result.unwrap(), RuleResult::passed("hi"));
    }

    #[laravel::test]
    async fn it_still_refuses_an_invalid_configuration_once_registered() {
        let registry = RuleRegistry::default().with(EchoRule);
        let rule = registry.get("echo").unwrap();

        let result = rule
            .check(&context(), &json!({}), Some(&json!({ "mesage": "hi" })))
            .await;

        assert!(result.unwrap_err().reason.contains("unknown field `mesage`"));
    }
}
