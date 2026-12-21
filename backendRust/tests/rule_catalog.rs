use app::models::Rule as RuleModel;
use app::vouchers::registry::RuleRegistry;
use app::vouchers::rules::even_day::{EvenDayConfig, EvenDayRule};
use app::vouchers::rules::{RuleContext, check, configure};
use laravel::testing::prelude::*;
use serde_json::json;

async fn catalog_rule(key: &str) -> RuleModel {
    RuleModel::query()
        .filter(RuleModel::key.eq(key))
        .first()
        .await
        .unwrap()
        .unwrap_or_else(|| panic!("the [{key}] rule is in the catalog"))
}

#[laravel::test]
async fn it_only_registers_keys_the_code_has_a_rule_for(_app: Application) {
    let rules = RuleModel::query().get().await.unwrap();
    let registry = RuleRegistry::catalog();

    assert!(!rules.is_empty());
    for rule in rules {
        assert!(
            registry.get(&rule.key).is_some(),
            "no rule of the code has the key [{}]",
            rule.key
        );
    }
}

#[laravel::test]
async fn it_registers_the_even_day_rule_with_paris_as_its_default_timezone(_app: Application) {
    let rule = catalog_rule("even_day").await;

    assert_eq!(rule.data, json!({ "timezone": "Europe/Paris" }));
    assert_eq!(
        configure::<EvenDayRule>(&rule.data, None).await.unwrap(),
        EvenDayConfig {
            timezone: "Europe/Paris".into()
        }
    );
}

#[laravel::test]
async fn it_lets_a_voucher_use_the_even_day_rule_with_its_defaults_only(_app: Application) {
    let rule = catalog_rule("even_day").await;
    let context = RuleContext {
        now: "2027-01-02T12:00:00+00:00[UTC]".parse().unwrap(),
    };

    assert!(check(&EvenDayRule, &context, &rule.data, None).await.unwrap().passed);
}
