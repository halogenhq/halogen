//! The Forge's own look (T44.5): the theme that Tailwind compiles from the asset module's components,
//! which the panel loads after its own stylesheet at the theme's content hash, and the anvil of the
//! logo, which the asset module draws on the dashboard's navigation item.

use app::models::Role;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::staff;

#[laravel::test]
async fn the_panel_loads_the_theme_after_its_own_stylesheet(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    let html = app.get("/admin").acting_as(&editor).await.text();
    let halogen = html
        .find("/vendor/halogen/app.css")
        .expect("the page loads Halogen's stylesheet");
    let theme = html
        .find(r#"<link rel="stylesheet" href="/build/halogen/theme.css?id="#)
        .expect("the page loads the theme at its content hash");
    assert!(
        halogen < theme,
        "the theme's utilities come after Halogen's styles: {html}"
    );
    Ok(())
}

#[laravel::test]
async fn the_dashboards_navigation_item_shows_the_forges_anvil(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    app.get("/admin").acting_as(&editor).await.assert_halogen().equals(
        "panel.icons",
        json!({ "dashboardNavigationItem": "custom:forge-anvil" }),
    );
    Ok(())
}
