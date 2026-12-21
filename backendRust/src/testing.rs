use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

/// Each test borrows its own numbered copy of the `DATABASE_URL` database (`promocode_rust_1`…),
/// migrated and rolled back after the test: the development data is never touched.
pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("CACHE_STORE", "memory"),
            ("OTEL_SDK_DISABLED", "true"),
            // A domain that never resolves: a test that forgets to fake Open-Meteo cannot reach it.
            ("OPEN_METEO_URL", "https://open-meteo.invalid/v1/forecast"),
        ])
        .refresh_database()
}
