use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn tests_run_on_a_migrated_copy_of_the_database(_app: Application) {
    let name = db::query!("SELECT current_database()")
        .scalar::<String>()
        .await
        .unwrap()
        .expect("a database name");
    let copy = name
        .strip_prefix("promocode_rust_")
        .unwrap_or_else(|| panic!("expected a numbered copy of promocode_rust, got {name}"));
    assert!(
        copy.parse::<u32>().is_ok(),
        "expected a numbered copy of promocode_rust, got {name}"
    );

    let cache_tables = db::query!("SELECT COUNT(*) FROM information_schema.tables WHERE table_name = 'cache'")
        .scalar::<i64>()
        .await
        .unwrap();
    assert_eq!(cache_tables, Some(1));
}
