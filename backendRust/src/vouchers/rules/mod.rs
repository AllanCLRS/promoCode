//! What a voucher rule is: a condition whose configuration is merged, decoded and validated
//! before it is evaluated.
//!
//! Adding a rule = implementing [`Rule`] and registering its key in the `rules` table.

use std::future::Future;

use laravel::time::ZonedDateTime;
use laravel::validation::{Validate, ValidationError};
use serde::de::DeserializeOwned;
use serde_json::Value;

pub mod even_day;
pub mod weather;

#[cfg(test)]
mod tests;

/// Everything a rule may need to know about the current check, built once per request.
///
/// Grows with future rules (cart, customer…) without changing any rule signature.
#[derive(Clone, Debug)]
pub struct RuleContext {
    /// When the check happens, in UTC.
    pub now: ZonedDateTime,
}

/// Outcome of one rule, with a message meant for the customer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleResult {
    pub passed: bool,
    pub message: String,
}

impl RuleResult {
    pub fn passed(message: impl Into<String>) -> Self {
        Self {
            passed: true,
            message: message.into(),
        }
    }

    pub fn failed(message: impl Into<String>) -> Self {
        Self {
            passed: false,
            message: message.into(),
        }
    }
}

/// A condition a voucher can require.
pub trait Rule: Send + Sync + 'static {
    /// Stable identifier, stored in `rules.key` and exposed by the API (e.g. "weather").
    const KEY: &'static str;

    /// Human-readable name, shown to the customer.
    const LABEL: &'static str;

    /// The configuration this rule accepts: decoded from JSON, then checked by its `#[validate]` rules.
    ///
    /// Mark it `#[serde(deny_unknown_fields)]`: a typo ("treshold") must fail loudly, not fall back
    /// to a default.
    type Config: DeserializeOwned + Validate + Send + Sync;

    /// Evaluates the rule with its configuration, already merged and validated.
    fn evaluate(&self, context: &RuleContext, config: Self::Config) -> impl Future<Output = RuleResult> + Send;
}

/// The effective configuration of a rule (defaults + voucher override) is invalid: a data error,
/// not something the customer did, so the check fails closed on that rule.
#[derive(Debug, thiserror::Error)]
#[error("Invalid configuration for the [{rule}] rule: {reason}")]
pub struct InvalidRuleConfiguration {
    pub rule: &'static str,
    pub reason: String,
}

/// Single entry point: a rule can never be evaluated with an unvalidated configuration.
///
/// `defaults` is the rule's `data`, `overrides` the `configuration` of the voucher's join row.
pub async fn check<R: Rule>(
    rule: &R,
    context: &RuleContext,
    defaults: &Value,
    overrides: Option<&Value>,
) -> Result<RuleResult, InvalidRuleConfiguration> {
    let config = configure::<R>(defaults, overrides).await?;

    Ok(rule.evaluate(context, config).await)
}

/// Strict override: each key given by the voucher replaces the default entirely, lists included.
pub async fn configure<R: Rule>(
    defaults: &Value,
    overrides: Option<&Value>,
) -> Result<R::Config, InvalidRuleConfiguration> {
    let invalid = |reason: String| InvalidRuleConfiguration { rule: R::KEY, reason };

    let Value::Object(defaults) = defaults else {
        return Err(invalid(format!("the rule data must be a JSON object, got {defaults}")));
    };
    let mut configuration = defaults.clone();
    match overrides {
        None | Some(Value::Null) => {}
        Some(Value::Object(overrides)) => configuration.extend(overrides.clone()),
        Some(overrides) => {
            return Err(invalid(format!(
                "the voucher configuration must be a JSON object, got {overrides}"
            )));
        }
    }

    // The error names the faulty key ("passes: invalid type…"), which serde_json alone leaves out.
    let config: R::Config =
        serde_path_to_error::deserialize(Value::Object(configuration)).map_err(|error| invalid(error.to_string()))?;

    match config.validate().await {
        Ok(()) => Ok(config),
        Err(ValidationError::Invalid(errors)) => Err(invalid(
            serde_json::to_string(&errors).unwrap_or_else(|_| errors.to_string()),
        )),
        Err(ValidationError::Failed(error)) => Err(invalid(error.to_string())),
    }
}
