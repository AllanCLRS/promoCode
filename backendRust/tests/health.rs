use laravel::testing::prelude::*;

#[laravel::test]
async fn the_health_route_reports_the_application_is_up(app: Application) {
    app.get("/up").await.assert_ok();
}
