use app::models::{Rule, Voucher, VoucherRule};
use laravel::db;
use laravel::model::{create, joined, update};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;

async fn voucher(code: &str) -> Voucher {
    create!(Voucher { code }).await.unwrap()
}

async fn rule(key: &str) -> Rule {
    create!(Rule { key }).await.unwrap()
}

#[laravel::test]
async fn it_identifies_vouchers_and_rules_with_time_ordered_uuid_v7(_app: Application) {
    assert_eq!(voucher("FECHO").await.id.get_version_num(), 7);
    assert_eq!(rule("even_day").await.id.get_version_num(), 7);
}

#[laravel::test]
async fn it_attaches_a_rule_to_a_voucher_with_its_own_id_and_configuration(_app: Application) {
    let voucher = voucher("FECHO").await;
    let rule = create!(Rule {
        key: "even_day",
        data: json!({ "timezone": "Europe/Paris" }),
    })
    .await
    .unwrap();

    voucher
        .rules()
        .attach((
            &rule,
            joined!(VoucherRule {
                configuration: Some(json!({ "min_temperature": 25 })),
            }),
        ))
        .await
        .unwrap();

    let attached = voucher.attached_rules().await.unwrap();
    assert_eq!(attached.len(), 1);
    assert_eq!(attached[0].join.id.get_version_num(), 7);
    assert_eq!(attached[0].join.configuration, Some(json!({ "min_temperature": 25 })));
    assert_eq!(attached[0].data, json!({ "timezone": "Europe/Paris" }));
}

#[laravel::test]
async fn it_defaults_the_rule_data_to_an_empty_object(_app: Application) {
    assert_eq!(rule("even_day").await.data, json!({}));
}

#[laravel::test]
async fn it_stores_a_missing_voucher_configuration_as_null(_app: Application) {
    let voucher = voucher("FECHO").await;

    voucher.rules().attach(&rule("even_day").await).await.unwrap();

    let attached = voucher.attached_rules().await.unwrap();
    assert_eq!(attached.len(), 1);
    assert_eq!(attached[0].join.configuration, None);
}

#[laravel::test]
async fn it_allows_the_same_rule_twice_on_a_voucher_each_with_its_own_configuration(_app: Application) {
    let voucher = voucher("FECHO").await;
    let weather = rule("weather").await;

    for city in ["Lyon", "Paris"] {
        voucher
            .rules()
            .attach((
                &weather,
                joined!(VoucherRule {
                    configuration: Some(json!({ "city": city })),
                }),
            ))
            .await
            .unwrap();
    }

    let cities: Vec<_> = voucher
        .attached_rules()
        .await
        .unwrap()
        .into_iter()
        .map(|rule| rule.join.configuration.unwrap()["city"].clone())
        .collect();
    assert_eq!(cities, [json!("Lyon"), json!("Paris")]);
}

#[laravel::test]
async fn it_returns_rules_in_the_order_they_were_attached(_app: Application) {
    let voucher = voucher("FECHO").await;
    let rules = [rule("first").await, rule("second").await, rule("third").await];

    for rule in rules.iter().rev() {
        voucher.rules().attach(rule).await.unwrap();
    }

    let attached: Vec<Uuid> = voucher
        .attached_rules()
        .await
        .unwrap()
        .iter()
        .map(|rule| rule.id)
        .collect();
    let expected: Vec<Uuid> = rules.iter().rev().map(|rule| rule.id).collect();
    assert_eq!(attached, expected);
}

#[laravel::test]
async fn it_derives_the_normalized_code_from_the_displayed_code(_app: Application) {
    let voucher = voucher(" FÉCHO ").await;

    assert_eq!(voucher.code, "FÉCHO");
    assert_eq!(voucher.normalized_code, "FECHO");
}

#[laravel::test]
async fn it_derives_the_normalized_code_again_when_the_code_changes(_app: Application) {
    let mut voucher = voucher("FÉCHO").await;

    update!(voucher { code: " Paipair\t" }).await.unwrap();

    let stored = Voucher::find(voucher.id).await.unwrap().unwrap();
    assert_eq!(
        (stored.code.as_str(), stored.normalized_code.as_str()),
        ("Paipair", "PAIPAIR")
    );
}

#[laravel::test]
async fn it_rejects_two_vouchers_whose_codes_only_differ_by_case_or_accents(_app: Application) {
    voucher("FÉCHO").await;

    let error = create!(Voucher { code: "fecho" }).await.unwrap_err();

    assert!(db::is_unique_violation(&error), "{error}");
}

#[laravel::test]
async fn it_rejects_two_rules_with_the_same_key(_app: Application) {
    rule("even_day").await;

    let error = create!(Rule { key: "even_day" }).await.unwrap_err();

    assert!(db::is_unique_violation(&error), "{error}");
}

#[laravel::test]
async fn it_detaches_its_rules_when_a_voucher_is_deleted(_app: Application) {
    let voucher = voucher("FECHO").await;
    let rule = rule("even_day").await;
    voucher.rules().attach(&rule).await.unwrap();

    voucher.delete().await.unwrap();

    assert_eq!(rule.vouchers().count().await.unwrap(), 0);
    assert!(Rule::find(rule.id).await.unwrap().is_some());
}

#[laravel::test]
async fn it_refuses_to_delete_a_rule_still_used_by_a_voucher(_app: Application) {
    let rule = rule("even_day").await;
    voucher("FECHO").await.rules().attach(&rule).await.unwrap();

    let error = rule.delete().await.unwrap_err();

    // PostgreSQL reports a RESTRICT as `restrict_violation` (23001), which `db::is_foreign_key_violation`
    // does not recognize: it only knows `foreign_key_violation` (23503).
    let refused = error
        .downcast_ref::<db::DatabaseError>()
        .and_then(db::DatabaseError::as_server_error)
        .unwrap_or_else(|| panic!("expected a database error, got {error}"));
    assert_eq!(refused.code.as_deref(), Some("23001"), "{error}");
    assert_eq!(
        refused.constraint.as_deref(),
        Some("voucher_rule_rule_id_foreign"),
        "{error}"
    );
}
