//! Tests of the samples of docs/production/security.md.

use app::models::User;
use laravel::testing::prelude::*;
use test_and_deploy::security::panel_of_the_network;

fn with_the_shops_network() -> Application {
    app::testing::create_with(panel_of_the_network::panel())
}

#[laravel::test(app = with_the_shops_network)]
async fn the_panel_opens_from_the_shops_network_alone(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    for (ip, status) in [([203, 0, 113, 10], 200), ([198, 51, 100, 7], 403)] {
        app.get("/admin/login")
            .with_ip(ip)
            .await
            .assert_status(status);
        app.get("/admin")
            .with_ip(ip)
            .acting_as(&admin)
            .await
            .assert_status(status);
    }
    Ok(())
}
