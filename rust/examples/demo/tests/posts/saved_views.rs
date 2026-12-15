//! The posts list's Views menu: the editors' views that they share with the newsroom, which others
//! apply or copy but only their owner changes, and the views that stay their owner's alone. Each title
//! keeps its own views, since a view names the title's own sections.

use app::admin::resources::PostResource;
use app::models::{Category, Post, Publication, Role, SavedView, Stage, User};
use halogen::SavedViewChanges;
use halogen::schema::TableDensity;
use halogen::schema::props::{TableLayout, TableState};
use halogen::testing::prelude::*;
use halogen::testing::{AssertableHalogenPage, SavedViewChoice};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{anvil, forge, staff};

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
async fn an_editors_shared_view_applies_for_another_editor_who_copies_it_but_cannot_change_it(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let colleague = staff(Role::Editor).await?;
    let tutorials = create!(Category::factory() { name: "Tutorials" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .filter_relationship(Post::category, tutorials.id)
        .query([("group", "stage")])
        .save_view::<PostResource>(SavedViewChoice::new("This week's tutorials").shared())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_back();

    let page = views(&app, &colleague).await;
    let shared = page.saved_view("This week's tutorials");
    assert!(!shared.is_own && shared.shared);
    assert_eq!(
        shared.state.query,
        format!("group=stage&filter%5Bcategory%5D={}", tutorials.id)
    );
    assert!(page.saved_views().can_share);

    // The colleague's copy is theirs, with the shared view's state.
    app.halogen()
        .tenant(&forge)
        .filter_relationship(Post::category, tutorials.id)
        .query([("group", "stage")])
        .save_view::<PostResource>(SavedViewChoice::new("My tutorials"))
        .acting_as_past_challenge(&colleague)
        .await
        .assert_redirect_back();
    let copy = views(&app, &colleague).await.saved_view("My tutorials");
    assert!(copy.is_own && !copy.shared);
    assert_eq!(copy.state, shared.state);

    let rename = SavedViewChanges {
        name: Some("Mine now".to_owned()),
        ..SavedViewChanges::default()
    };
    app.halogen()
        .tenant(&forge)
        .update_view::<PostResource>(&shared.id, rename)
        .acting_as_past_challenge(&colleague)
        .await
        .assert_status(404);
    app.halogen()
        .tenant(&forge)
        .delete_view::<PostResource>(&shared.id)
        .acting_as_past_challenge(&colleague)
        .await
        .assert_status(404);
    views(&app, &editor).await.saved_view("This week's tutorials");

    // The Anvil's posts list offers neither view, which name a section of The Forge.
    let anvil = anvil().await?;
    anvil.users().attach(&colleague).await?;
    let theirs = views_of(&app, &anvil, &colleague).await;
    theirs.assert_saved_view_missing("This week's tutorials");
    theirs.assert_saved_view_missing("My tutorials");
    Ok(())
}

#[laravel::test]
async fn a_private_view_is_its_owners_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let colleague = staff(Role::Editor).await?;

    app.halogen()
        .tenant(&forge)
        .filter(Post::stage, [Stage::Draft])
        .save_view::<PostResource>(SavedViewChoice::new("My drafts"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_back();
    let mine = views(&app, &editor).await.saved_view("My drafts");

    views(&app, &colleague).await.assert_saved_view_missing("My drafts");
    let share = SavedViewChanges {
        shared: Some(true),
        ..SavedViewChanges::default()
    };
    app.halogen()
        .tenant(&forge)
        .update_view::<PostResource>(&mine.id, share.clone())
        .acting_as_past_challenge(&colleague)
        .await
        .assert_status(404);
    app.halogen()
        .tenant(&forge)
        .delete_view::<PostResource>(&mine.id)
        .acting_as_past_challenge(&colleague)
        .await
        .assert_status(404);

    // Its owner renames it, shares it and deletes it.
    app.halogen()
        .tenant(&forge)
        .update_view::<PostResource>(&mine.id, share)
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_back();
    assert!(views(&app, &colleague).await.saved_view("My drafts").shared);
    app.halogen()
        .tenant(&forge)
        .delete_view::<PostResource>(&mine.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_back();
    views(&app, &editor).await.assert_saved_view_missing("My drafts");
    Ok(())
}

#[laravel::test]
async fn only_the_policys_roles_share_their_views(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;

    assert!(!views(&app, &author).await.saved_views().can_share);
    app.halogen()
        .tenant(&forge)
        .save_view::<PostResource>(SavedViewChoice::new("Mine").shared())
        .acting_as_past_challenge(&author)
        .await
        .assert_status(403);
    app.halogen()
        .tenant(&forge)
        .save_view::<PostResource>(SavedViewChoice::new("Mine"))
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect_back();
    let mine = views(&app, &author).await.saved_view("Mine");
    let share = SavedViewChanges {
        shared: Some(true),
        ..SavedViewChanges::default()
    };
    app.halogen()
        .tenant(&forge)
        .update_view::<PostResource>(&mine.id, share)
        .acting_as_past_challenge(&author)
        .await
        .assert_status(403);
    Ok(())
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
