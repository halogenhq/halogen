//! The samples of docs/panels/index.md.

use std::collections::HashMap;

use app::models::{Order, OrderStatus, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use panels::index::keep_for_the_request::set_packing_country;
use panels::index::read_for_the_request::OrderResource;

fn with_the_packing_country() -> Application {
    app::testing::create_with(
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<OrderResource>()
            .middleware(set_packing_country),
    )
}

#[laravel::test(app = with_the_packing_country)]
async fn a_badge_reads_what_the_middleware_found(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    create!(Order::factory() {
        status: OrderStatus::Processing,
        shipping_country: "Iceland"
    })
    .await?;

    let page = app
        .get("/admin/orders")
        .acting_as(&staff)
        .with_session(HashMap::from([("packing_country", "Iceland")]))
        .await
        .assert_halogen()
        .reload_only(&["navigationBadges"])
        .await;
    let badges = page.prop("navigationBadges").expect("the badges");
    assert_eq!(badges["/admin/orders"]["label"], "1");
    Ok(())
}
