//! The posts list's Views menu, once the table drops a filter that a view was saved with.

use app::admin::resources::PostResource;
use app::models::{Publication, Role, SavedView, User};
use halogen::schema::TableDensity;
use halogen::schema::props::{TableLayout, TableState};
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

async fn views(app: &Application, user: &User) -> AssertableHalogenPage {
    views_of(app, &forge().await.expect("The Forge"), user).await
}

/// The posts list of `title`, as `user` opens it.
async fn views_of(app: &Application, title: &Publication, user: &User) -> AssertableHalogenPage {
    app.halogen()
        .tenant(title)
        .index::<PostResource>()
        .acting_as_past_challenge(user)
        .await
        .assert_halogen()
}

#[laravel::test]
async fn a_view_saved_with_a_filter_the_table_dropped_applies_without_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    // A view from before the table dropped its `featured` filter, its sort by `views` and its
    // `views` column.
    create!(SavedView {
        user_id: editor.id,
        panel: format!("/admin/{}", forge.id),
        resource: "posts",
        name: "Featured drafts",
        state: Json(TableState {
            query: "filter[featured]=1&filter[stage][]=draft&sort=-views&page=4".to_owned(),
            layout: Some(TableLayout {
                column_visibility: [("views".to_owned(), false), ("slug".to_owned(), true)].into(),
                column_order: vec!["views".to_owned(), "title".to_owned()],
                pinned: vec![],
                column_sizing: [("views".to_owned(), 120)].into(),
                density: TableDensity::Comfortable,
            }),
        }),
        shared: false,
        is_default: false,
    })
    .await?;

    let view = views(&app, &editor).await.saved_view("Featured drafts");
    assert_eq!(view.state.query, "filter%5Bstage%5D%5B%5D=draft");
    let layout = view.state.layout.expect("the view keeps its layout");
    assert_eq!(layout.column_visibility, [("slug".to_owned(), true)].into());
    assert_eq!(layout.column_order, ["title"]);
    assert!(layout.column_sizing.is_empty());
    Ok(())
}
