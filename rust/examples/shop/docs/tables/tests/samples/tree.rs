//! The test sample of docs/tables/tree.md.

//#region tables/tree/test
use app::models::{Category, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;
use tables::tree::move_records::CategoryResource;

/// Omit `app = with_category_tree` if the application's own panel has the list.
fn with_category_tree() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<CategoryResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_category_tree)]
async fn an_admin_moves_coffee_before_headphones(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let named = async |name: &'static str| {
        Category::query()
            .filter(Category::name.eq(name))
            .first_or_fail()
            .await
    };
    let (audio, headphones, coffee) = (
        named("Audio").await?,
        named("Headphones").await?,
        named("Coffee").await?,
    );

    app.halogen()
        .move_record::<CategoryResource>(
            coffee.id,
            Some(&audio.id.to_string()),
            Some(&headphones.id.to_string()),
        )
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_has(
        "categories",
        json!({ "id": coffee.id, "parent_id": audio.id, "position": 1 }),
    )
    .await;
    Ok(())
}
//#endregion tables/tree/test
