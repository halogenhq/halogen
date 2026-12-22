//! The test sample of docs/tables/reordering.md.

//#region tables/reordering/test
use app::models::{Category, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;
use tables::reordering::make_table_reorderable::CategoryResource;

/// Omit `app = with_ordered_menu` if the application's own panel has the list.
fn with_ordered_menu() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<CategoryResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_ordered_menu)]
async fn an_admin_moves_the_second_category_up(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let mut categories = Category::query()
        .order_by(Category::position.asc())
        .get()
        .await?;
    categories.swap(0, 1);

    app.halogen()
        .reorder::<CategoryResource>(categories.iter().map(|category| category.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_has(
        "categories",
        json!({ "id": categories[0].id, "position": 1 }),
    )
    .await;
    Ok(())
}
//#endregion tables/reordering/test
