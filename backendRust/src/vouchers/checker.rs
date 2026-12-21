//! Checks whether a voucher can be used right now.

use std::fmt::Display;

use laravel::model::Joined;
use laravel::time::ZonedDateTime;

use super::code_normalizer;
use super::registry::RuleRegistry;
use super::rules::{RuleContext, RuleResult};
use crate::models::{Rule, Voucher, VoucherRule};

/// What the customer reads when a rule cannot be checked: the cause is a data error, logged for the team.
pub const UNAVAILABLE_MESSAGE: &str = "Cette condition ne peut pas être vérifiée pour le moment.";

/// The result of one rule of a voucher, with the identity of that rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleCheck {
    pub key: &'static str,
    pub label: &'static str,
    pub result: RuleResult,
}

#[derive(Clone, Debug)]
pub struct VoucherCheckResult {
    /// As displayed to customers, accents included (e.g. "FÉCHO").
    pub code: String,
    /// One per rule of the voucher, in order.
    pub checks: Vec<RuleCheck>,
    pub checked_at: ZonedDateTime,
}

impl VoucherCheckResult {
    /// A voucher is valid when all its rules pass (so a voucher without rules is always valid).
    pub fn is_valid(&self) -> bool {
        self.checks.iter().all(|check| check.result.passed)
    }
}

pub struct VoucherChecker {
    registry: RuleRegistry,
}

impl VoucherChecker {
    pub fn new(registry: RuleRegistry) -> Self {
        Self { registry }
    }

    /// Checks the voucher matching `code`, as a customer typed it.
    ///
    /// `None` when no active voucher matches: an inactive voucher is reported the same way, so the
    /// API does not reveal that it exists.
    pub async fn check(&self, code: &str) -> laravel::Result<Option<VoucherCheckResult>> {
        let found = Voucher::query()
            .filter(Voucher::normalized_code.eq(code_normalizer::normalize(code)) & Voucher::is_active.eq(true))
            .first()
            .await?;
        let Some(voucher) = found else {
            return Ok(None);
        };

        let context = RuleContext { now: laravel::now() };

        // Every rule is evaluated, even after a failure, so the customer sees every unmet condition.
        let mut checks = Vec::new();
        for rule in voucher.attached_rules().await? {
            checks.push(self.check_rule(&voucher, &rule, &context).await);
        }

        Ok(Some(VoucherCheckResult {
            code: voucher.code,
            checks,
            checked_at: context.now,
        }))
    }

    async fn check_rule(
        &self,
        voucher: &Voucher,
        rule: &Joined<Rule, VoucherRule>,
        context: &RuleContext,
    ) -> RuleCheck {
        let Some(handler) = self.registry.get(&rule.key) else {
            log_misconfiguration(voucher, rule, "no rule of the code has this key");

            return RuleCheck {
                key: "unavailable",
                label: "Condition",
                result: RuleResult::failed(UNAVAILABLE_MESSAGE),
            };
        };

        let result = match handler
            .check(context, &rule.data, rule.join.configuration.as_ref())
            .await
        {
            Ok(result) => result,
            Err(error) => {
                log_misconfiguration(voucher, rule, error);

                RuleResult::failed(UNAVAILABLE_MESSAGE)
            }
        };

        RuleCheck {
            key: handler.key(),
            label: handler.label(),
            result,
        }
    }
}

/// A data error: the check fails closed on this rule and keeps checking the others, and the team is told.
fn log_misconfiguration(voucher: &Voucher, rule: &Joined<Rule, VoucherRule>, error: impl Display) {
    tracing::error!(
        voucher = %voucher.code,
        rule = %rule.key,
        voucher_rule_id = %rule.join.id,
        error = %error,
        "Misconfigured voucher rule.",
    );
}
