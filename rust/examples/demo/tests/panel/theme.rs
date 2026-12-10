//! The Forge's own look (T44.5): the theme that Tailwind compiles from Halogen's stylesheet and the
//! asset module's components, which the panel loads in place of its own stylesheet at the theme's
//! content hash, and the anvil of the logo on the dashboard's navigation item, from lucide's set like
//! the panel's other icons (U15).

use app::models::Role;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::ActingAsStaff;
use crate::support::staff;

#[laravel::test]
async fn the_theme_replaces_the_panels_stylesheet(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    let html = app.get("/admin/forge").acting_as_staff(&editor).await.text();
    let fonts = html
        .find("/vendor/halogen-react/fonts.css?id=")
        .expect("the page loads Halogen's fonts");
    let theme = html
        .find(r#"<link rel="stylesheet" href="/build/halogen/theme.css?id="#)
        .expect("the page loads the theme at its content hash");
    assert!(fonts < theme, "{html}");
    // Both compiles' utilities on one page would let the theme's `border` beat Halogen's variants.
    assert!(
        !html.contains("/vendor/halogen-react/app.css"),
        "the theme holds Halogen's styles: {html}"
    );
    Ok(())
}

#[laravel::test]
async fn the_dashboards_navigation_item_shows_the_forges_anvil(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    app.get("/admin/forge")
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("panel.icons", json!({ "dashboardNavigationItem": "anvil" }));
    Ok(())
}
