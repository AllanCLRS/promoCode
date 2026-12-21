use std::sync::Arc;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::config::services::OpenMeteo;
use crate::vouchers::checker::VoucherChecker;
use crate::vouchers::registry::RuleRegistry;
use crate::weather::{CachedWeatherProvider, OpenMeteoWeatherProvider, WeatherProvider};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            // Rules ask for `dyn WeatherProvider`: Open-Meteo, behind a cache.
            app.singleton_as(async |app| {
                let open_meteo = app.config().section::<OpenMeteo>();
                let provider = CachedWeatherProvider::new(
                    Arc::new(OpenMeteoWeatherProvider::new(open_meteo)),
                    open_meteo.cache_ttl,
                );

                Ok(Arc::new(provider) as Arc<dyn WeatherProvider>)
            });

            // Every rule of the code, built with the services they need.
            app.singleton(async |app| {
                let weather = app.resolve::<dyn WeatherProvider>().await?;

                Ok(VoucherChecker::new(RuleRegistry::catalog(weather)))
            });
        })
        .with_routing(|routing, _| {
            routing.health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
