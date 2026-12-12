//! The order of the website's menu, which the editors keep by dragging the sections' rows in the
//! Categories list: every section of the title takes a place, and a list that changed since it
//! loaded writes nothing.

use app::admin::resources::CategoryResource;
use app::models::{Category, Role};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};

const LIST: &str = "/admin/forge/categories";

#[laravel::test]
async fn an_editor_puts_the_sections_in_the_menus_order(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    for (position, slug) in (1..).zip(["news", "events", "opinion"]) {
        create!(Category::factory() { name: slug, slug, position })
            .recycle(&forge)
            .await?;
    }

    app.halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.reorderable", true)
        .equals("records.data.0.slug", "news");
    // The list shows the order already, so it comes back without a toast.
    app.halogen()
        .tenant(&forge)
        .reorder::<CategoryResource>(["opinion", "news", "events"])
        .acting_as_staff(&editor)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .equals("records.data.0.slug", "opinion")
        .equals("records.data.2.slug", "events")
        .missing_flash("toasts");
    for (position, slug) in (1..).zip(["opinion", "news", "events"]) {
        app.assert_database_has("categories", json!({ "slug": slug, "position": position }))
            .await;
    }
    Ok(())
}

#[laravel::test]
async fn a_list_that_changed_since_it_loaded_keeps_its_order(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    for (position, slug) in (1..).zip(["news", "events", "opinion"]) {
        create!(Category::factory() { name: slug, slug, position })
            .recycle(&forge)
            .await?;
    }

    // Another editor added Opinion after this list loaded.
    app.halogen()
        .tenant(&forge)
        .reorder::<CategoryResource>(["events", "news"])
        .acting_as_staff(&editor)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The list changed since it loaded. Reorder it again.");
    app.assert_database_has("categories", json!({ "slug": "news", "position": 1 }))
        .await;
    app.assert_database_has("categories", json!({ "slug": "events", "position": 2 }))
        .await;

    // A section of another title, or one deleted since, names no section of this list.
    let anvil_news = create!(Category::factory() { name: "Anvil news", slug: "anvil-news" }).await?;
    app.halogen()
        .tenant(&forge)
        .reorder::<CategoryResource>(["opinion", "news", anvil_news.slug.as_str()])
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    app.halogen()
        .tenant(&forge)
        .reorder::<CategoryResource>(["news", "news", "events"])
        .acting_as_staff(&editor)
        .await
        .assert_unprocessable()
        .assert_invalid(&["keys"]);
    app.assert_database_has("categories", json!({ "slug": "opinion", "position": 3 }))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_editors_alone_keep_the_menus_order(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (author, moderator) = (staff(Role::Author).await?, staff(Role::Moderator).await?);
    for (position, slug) in (1..).zip(["news", "events"]) {
        create!(Category::factory() { name: slug, slug, position })
            .recycle(&forge)
            .await?;
    }

    for member in [&author, &moderator] {
        app.halogen()
            .tenant(&forge)
            .index::<CategoryResource>()
            .acting_as_staff(member)
            .await
            .assert_halogen()
            .missing("resource.table.reorderable");
        app.halogen()
            .tenant(&forge)
            .reorder::<CategoryResource>(["events", "news"])
            .acting_as_staff(member)
            .await
            .assert_forbidden();
    }
    app.assert_database_has("categories", json!({ "slug": "news", "position": 1 }))
        .await;
    Ok(())
}
