//! Listing, creating, updating and deleting posts under the post policy, one by one and in bulk, and
//! the list's pages.

use app::admin::resources::PostResource;
use app::models::{Post, Stage, User};
use halogen::Status;
use halogen::action::{DeleteAction, DeleteBulkAction};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Map;

use crate::edit_of;
use crate::support::ActingAsStaff;
use crate::support::{Queries, draft, forge};

#[laravel::test]
async fn posts_are_listed_with_search_sort_and_filters(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let rusty = create!(User::factory().has(User::publications, &forge) { name: "Rusty Quill" }).await?;
    let tips = create!(Post::factory().published() { user: &rusty, title: "Rust tips" })
        .recycle(&forge)
        .await?;
    let traps = create!(Post::factory() { user: &rusty, title: "Rust traps" })
        .recycle(&forge)
        .await?;
    let laravel = create!(Post::factory() { user: &editor, title: "Laravel" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .search("quill")
        .sort(Post::title, SortDirection::Desc)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .resource::<PostResource>()
        .assert_table_column_exists(Post::title)
        .assert_table_filter_exists("stage")
        .assert_form_field_exists("user_id")
        .equals("resource.modelLabel", "post")
        .equals("resource.pluralModelLabel", "posts")
        .equals("resource.recordTitleAttribute", "title")
        .assert_count_table_records(2)
        .assert_can_see_table_records([tips.id, traps.id])
        .assert_can_not_see_table_records([laravel.id])
        .equals("records.data.0.title", "Rust traps")
        .equals("records.data.0.slug", "rust-traps")
        .equals("records.data.1.title", "Rust tips");

    app.halogen()
        .tenant(&forge)
        .filter(Post::published, true)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([tips.id]);

    app.halogen()
        .tenant(&forge)
        .filter(Post::stage, Stage::Draft)
        .sort(Post::title, SortDirection::Asc)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(2)
        .equals("records.data.0.title", "Laravel");
    Ok(())
}

#[laravel::test]
async fn the_newsroom_lists_posts_first(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    let navigation = page.prop("panel.navigation").and_then(|groups| groups.as_array());
    let newsroom = navigation
        .into_iter()
        .flatten()
        .find(|group| group["label"] == "Newsroom")
        .expect("the Newsroom group");
    assert_eq!(
        newsroom["items"][0],
        json!({
            "label": "Posts",
            "url": "/admin/forge/posts",
            "icon": "newspaper",
            "activePattern": "/admin/forge/posts*",
            "sort": 1,
            "children": [{
                "label": "Categories",
                "url": "/admin/forge/categories",
                "icon": "folder",
                "activePattern": "/admin/forge/categories*",
                "sort": 3,
            }],
        })
    );
    Ok(())
}

#[laravel::test]
async fn posts_are_created_through_the_model_hooks_and_events(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    use laravel::model::Created;

    let editor = User::factory().has(User::publications, &forge).create().await?;
    let events = laravel::event::fake();

    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(json!({
            "id": 4242,
            "user_id": editor.id.to_string(),
            "title": "Hello World",
            "slug": "not-from-input",
            "excerpt": "First",
            "published": true,
            "published_at": "2026-12-02T10:00:00Z",
            "lock_version": 99,
        }))
        .acting_as_staff(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .resource::<PostResource>()
        .assert_notified(Status::Success, "Post created")
        .assert_has_no_form_errors();

    let post = Post::first_where(Post::title.eq("Hello World"))
        .await?
        .expect("the post was created");
    assert_ne!(post.id, 4242, "id isn't a form field");
    assert_eq!(post.slug, "hello-world", "the creating hook sets the slug");
    assert_eq!(post.lock_version, 0, "the version isn't a form field");
    assert_eq!(post.user_id, editor.id);
    assert!(post.published && post.published_at.is_some());
    events.assert_dispatched_where::<Created<Post>>(|event| event.model.id == post.id);
    Ok(())
}

#[laravel::test]
async fn posts_are_validated_before_anything_is_written(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(FormData::new().set(Post::excerpt, "No title"))
        .acting_as_staff(&author)
        .submitted_from("/admin/forge/posts/create")
        .await
        .assert_redirect_back_with_errors(&["title"]);

    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(json!({ "title": "Typed", "reading_time": "nope" }))
        .acting_as_staff(&author)
        .await
        .assert_unprocessable()
        .assert_invalid(&["reading_time"]);
    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(json!({ "title": "Typed", "published": "yes" }))
        .acting_as_staff(&author)
        .await
        .assert_unprocessable()
        .assert_invalid(&["published"]);

    app.assert_database_missing("posts", json!({ "title": "Typed" })).await;
    app.assert_database_missing("posts", json!({ "excerpt": "No title" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn posts_are_updated_through_the_model_hooks_under_policy(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    use laravel::model::Updated;

    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let moderator = User::factory()
        .has(User::publications, &forge)
        .moderator()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &author, title: "Old title", excerpt: "Kept" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .equals("record.id", post.id)
        .equals("record.title", "Old title");

    let events = laravel::event::fake();
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "New title")
                .set(Post::slug, "ignored")
                .set(Post::published_at, None),
        )
        .acting_as_staff(&author)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Post saved");
    let updated = Post::find_or_fail(post.id).await?;
    assert_eq!(updated.slug, "new-title", "the updating hook rewrites the slug");
    assert_eq!(
        updated.excerpt.as_deref(),
        Some("Kept"),
        "a missing field keeps its value"
    );
    events.assert_dispatched_where::<Updated<Post>>(|event| event.changes.has(Post::title));

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&updated).set(Post::excerpt, None))
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(
        Post::find_or_fail(post.id).await?.excerpt,
        None,
        "null clears a nullable column"
    );

    // Moderators read the posts but write none.
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&moderator)
        .await
        .assert_forbidden();
    let denied = app
        .halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Hijacked"))
        .acting_as_staff(&moderator)
        .from("/admin/forge/posts")
        .await;
    denied.assert_redirect_to("/admin/forge/posts");
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&moderator)
        .with_cookies_from(&denied)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can only edit your own posts.");
    app.assert_database_has("posts", json!({ "id": post.id, "title": "New title" }))
        .await;
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>("not-a-key")
        .acting_as_staff(&author)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_published_post_is_unpublished_before_it_is_deleted(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    use halogen::ResourceActions;
    use laravel::model::Deleted;

    let editor = User::factory().has(User::publications, &forge).create().await?;
    let published = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;
    let draft = create!(Post::factory() { user: &editor }).recycle(&forge).await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, DeleteAction>(published.id, ())
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .await
        .assert_forbidden()
        .assert_see("Unpublish the post before deleting it.");
    app.assert_database_has("posts", json!({ "id": published.id })).await;
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, DeleteAction>(draft.id, ())
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to("/admin/forge/posts");
    app.assert_database_missing("posts", json!({ "id": draft.id })).await;

    let drafts = Post::factory()
        .for_(Post::user, &editor)
        .count(2)
        .recycle(&forge)
        .create()
        .await?;
    let events = laravel::event::fake();
    let keys: Vec<String> = [published.id, drafts[0].id, drafts[1].id, 424242]
        .iter()
        .map(ToString::to_string)
        .chain(["not-a-key".to_owned()])
        .collect();
    let outcome = app
        .halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            PostResource::new()
                .run_bulk_action(&editor, "delete", &keys, Default::default(), Map::new(), &[], true)
                .await
        })
        .await?;
    assert_eq!(
        (outcome.total(), outcome.succeeded(), outcome.failed()),
        (5, 2, 0),
        "the published post and the bad keys are rejected"
    );
    events.assert_dispatched_times::<Deleted<Post>>(2);
    app.assert_database_has("posts", json!({ "id": published.id })).await;
    app.assert_database_missing("posts", json!({ "id": drafts[1].id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn viewers_delete_no_post(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = User::factory()
        .has(User::publications, &forge)
        .viewer()
        .create()
        .await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let draft = draft(&author, "Kept").await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, DeleteAction>(draft.id, ())
        .acting_as_staff(&viewer)
        .from("/admin/forge/posts")
        .await
        .assert_forbidden();

    // The list is read-only for a Viewer, so it refuses a selection's action outright.
    let panel = app.halogen().tenant(&forge);
    for request in [
        panel.call_bulk_action::<PostResource, DeleteBulkAction>([draft.id], ()),
        panel.call_bulk_action_on_matching::<PostResource, DeleteBulkAction>(()),
    ] {
        request
            .acting_as_staff(&viewer)
            .from("/admin/forge/posts")
            .await
            .assert_forbidden();
    }
    app.assert_database_has("posts", json!({ "id": draft.id })).await;
    Ok(())
}

#[laravel::test]
async fn a_new_post_belongs_to_the_staff_member_who_writes_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    // The create page has no author to choose, and the server ignores one that the input forges.
    let page = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&author)
        .await
        .assert_halogen();
    assert_eq!(page.form_field("user_id")["hiddenOn"], json!(["create"]));
    for (user_id, title) in [(editor.id, "Impersonated"), (424242, "Orphan")] {
        app.halogen()
            .tenant(&forge)
            .store::<PostResource>(FormData::new().set(Post::user_id, user_id).set(Post::title, title))
            .acting_as_staff(&author)
            .await
            .assert_redirect_contains("/edit");
        let post = Post::first_where(Post::title.eq(title)).await?.expect("created");
        assert_eq!(post.user_id, author.id, "the writer who creates the post is its author");
    }

    let post = draft(&author, "Mine").await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::user_id, editor.id)
                .set(Post::title, "Reassigned"),
        )
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.title, "Reassigned");
    assert_eq!(post.user_id, author.id, "an edit can't hand the post to someone else");
    Ok(())
}

#[laravel::test]
async fn the_create_form_carries_its_defaults_and_client_hints(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    page.component("Halogen/Resources/Create").resource::<PostResource>();
    assert_eq!(page.form_field("title")["maxLength"], 255);
    assert_eq!(page.form_field("title")["autofocus"], true);
    assert_eq!(page.form_field("stage")["default"], "draft");
    assert_eq!(page.form_field("published")["component"], "Toggle");
    assert_eq!(page.form_field("published")["default"], false);

    // What the renderer submits: the toggle's default, and null for empty nullable inputs.
    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(json!({
            "title": "From the form",
            "excerpt": null,
            "published": false,
            "published_at": null,
        }))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "From the form", "published": false }))
        .await;
    Ok(())
}

#[laravel::test]
async fn create_another_returns_to_a_blank_create_form(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    app.post("/admin/forge/posts?_another=1")
        .json(json!({ "user_id": editor.id, "title": "One of many" }))
        .acting_as_staff(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Create")
        .assert_notified(Status::Success, "Post created");
    app.assert_database_has("posts", json!({ "title": "One of many" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn posts_are_bulk_deleted_under_policy(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let published = create!(Post::factory().published() { user: &editor, title: "Rust tips" })
        .recycle(&forge)
        .await?;
    let drafts = Post::factory()
        .for_(Post::user, &editor)
        .count(2)
        .recycle(&forge)
        .create()
        .await?;

    let response = app
        .halogen()
        .tenant(&forge)
        .call_bulk_action::<PostResource, DeleteBulkAction>(
            [published.id, drafts[0].id, drafts[1].id, drafts[1].id, 424242],
            (),
        )
        .acting_as_staff(&editor)
        .from("/admin/forge/posts?page=2")
        .await;
    response.assert_redirect_to("/admin/forge/posts?page=2");
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .with_cookies_from(&response)
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 2, skipped 2.")
        .assert_can_see_table_records([published.id])
        .assert_can_not_see_table_records([drafts[0].id]);
    app.assert_database_has("posts", json!({ "id": published.id })).await;
    app.assert_database_missing("posts", json!({ "id": drafts[0].id }))
        .await;

    // With `all`, the search and filters of the query string pick the records, and `keys` is ignored.
    let rust = create!(Post::factory() { user: &editor, title: "Rust traps" })
        .recycle(&forge)
        .await?;
    let laravel = create!(Post::factory() { user: &editor, title: "Laravel" })
        .recycle(&forge)
        .await?;
    let response = app
        .post(
            format!(
                "/admin/forge/posts/bulk-actions/delete?search={}&sort=-title&page=3",
                rust.id
            )
            .as_str(),
        )
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .json(json!({ "all": true, "keys": [laravel.id.to_string()] }))
        .await;
    response.assert_redirect_to("/admin/forge/posts");
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .with_cookies_from(&response)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 1.")
        .assert_can_not_see_table_records([rust.id])
        .assert_can_see_table_records([laravel.id, published.id]);

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<PostResource, DeleteBulkAction>([published.id], ())
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Deleted 0, skipped 1.");
    for url in [
        "/admin/forge/missing/bulk-actions/delete",
        "/admin/forge/posts/bulk-actions/archive",
    ] {
        app.post(url)
            .acting_as_staff(&editor)
            .json(json!({ "keys": [] }))
            .await
            .assert_not_found();
    }
    Ok(())
}

#[laravel::test]
async fn all_matching_posts_are_bulk_deleted_across_pages(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    Post::factory()
        .for_(Post::user, &editor)
        .count(105)
        .recycle(&forge)
        .create()
        .await?;
    let published = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .call_bulk_action_on_matching::<PostResource, DeleteBulkAction>(())
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 105, skipped 1.")
        .assert_count_table_records(1)
        .assert_can_see_table_records([published.id]);
    Ok(())
}

#[laravel::test]
async fn bulk_deletions_are_scoped_by_filters_and_skip_bad_keys(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let bob = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let anns = Post::factory()
        .for_(Post::user, &ann)
        .count(2)
        .recycle(&forge)
        .create()
        .await?;
    Post::factory()
        .for_(Post::user, &bob)
        .count(2)
        .recycle(&forge)
        .create()
        .await?;

    app.halogen()
        .tenant(&forge)
        .filter_relationship(Post::user, bob.id)
        .call_bulk_action_on_matching::<PostResource, DeleteBulkAction>(())
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 2.")
        .assert_count_table_records(2);

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<PostResource, DeleteBulkAction>(
            ["abc".to_owned(), "4.2".to_owned(), anns[0].id.to_string()],
            (),
        )
        .acting_as_staff(&ann)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 2.")
        .assert_can_not_see_table_records([anns[0].id])
        .assert_can_see_table_records([anns[1].id]);
    app.assert_database_missing("posts", json!({ "id": anns[0].id })).await;
    app.assert_database_has("posts", json!({ "id": anns[1].id })).await;
    Ok(())
}

#[laravel::test]
async fn bulk_deletions_are_capped(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = draft(&editor, "Kept").await?;

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<PostResource, DeleteBulkAction>((1_000_001..=1_001_000).chain([post.id]), ())
        .acting_as_staff(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Select at most 1000 records at once.");
    app.assert_database_has("posts", json!({ "id": post.id })).await;
    Ok(())
}

#[laravel::test]
async fn a_delete_from_the_list_keeps_its_search_filters_and_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let posts = Post::factory()
        .for_(Post::user, &editor)
        .count(4)
        .recycle(&forge)
        .create()
        .await?;
    let list = "/admin/forge/posts?search=a&filter%5Bpublished%5D=0&page=2";

    let delete = |post: &Post, from: &str| {
        app.halogen()
            .tenant(&forge)
            .call_action::<PostResource, DeleteAction>(post.id, ())
            .acting_as_staff(&editor)
            .from(from)
    };
    delete(&posts[0], list).await.assert_redirect_to(list);
    delete(&posts[1], &format!("http://localhost{list}"))
        .await
        .assert_redirect_to(list);
    // The redirect stays on the panel's own list, whatever origin the `Referer` names.
    delete(&posts[2], &format!("https://elsewhere.test{list}"))
        .await
        .assert_redirect_to(list);

    // From the record's own page, the list starts afresh rather than going back to the deleted record.
    delete(
        &posts[3],
        &app.halogen().tenant(&forge).edit_url::<PostResource>(posts[3].id),
    )
    .await
    .assert_redirect_to("/admin/forge/posts");
    for post in &posts {
        app.assert_database_missing("posts", json!({ "id": post.id })).await;
    }
    Ok(())
}

#[laravel::test]
async fn pages_hold_ten_posts_unless_asked_for_an_offered_size(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    for (asked, per_page) in [
        (None, 10),
        (Some(25), 25),
        (Some(100), 100),
        (Some(7), 10),
        (Some(500), 10),
        (Some(0), 10),
    ] {
        app.halogen()
            .tenant(&forge)
            .query(asked.map(|asked| ("per_page", asked)))
            .index::<PostResource>()
            .acting_as_staff(&editor)
            .await
            .assert_halogen()
            .equals("records.per_page", per_page);
    }
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.paginationPageOptions", json!([10, 25, 50, 100]))
        .equals("resource.table.defaultPaginationPageOption", 10)
        .equals("resource.table.maxSelectableRecords", 1000)
        .missing("resource.table.selectCurrentPageOnly")
        .has("records.links");
    Ok(())
}

/// Counts the queries that count the posts from now on.
fn post_counts() -> Queries {
    Queries::matching(|sql| sql.starts_with("select count(") && sql.contains("from posts"))
}

#[laravel::test]
async fn a_page_past_the_last_shows_the_last_page_and_counts_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    Post::factory()
        .for_(Post::user, &editor)
        .count(12)
        .recycle(&forge)
        .create()
        .await?;
    let counts = post_counts();

    app.halogen()
        .tenant(&forge)
        .query([("page", 999)])
        .index::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("records.current_page", 2)
        .equals("records.last_page", 2)
        .equals("records.total", 12)
        .equals("records.from", 11)
        .has_count("records.data", 2);
    assert_eq!(counts.count(), 1);
    Ok(())
}

#[laravel::test]
async fn posts_that_sort_alike_appear_on_exactly_one_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let mut expected = Vec::new();
    for _ in 0..25 {
        expected.push(
            create!(Post::factory() { user: &editor, stage: Stage::Draft })
                .recycle(&forge)
                .await?
                .id,
        );
    }
    let mut seen = Vec::new();
    for page in 1..=3 {
        let page = app
            .halogen()
            .tenant(&forge)
            .sort(Post::published_at, SortDirection::Asc)
            .query([("page", page)])
            .index::<PostResource>()
            .acting_as_staff(&editor)
            .await
            .assert_halogen();
        let records = page.prop("records.data").and_then(|records| records.as_array());
        seen.extend(
            records
                .into_iter()
                .flatten()
                .map(|record| record["id"].as_i64().unwrap()),
        );
    }
    seen.sort();
    assert_eq!(seen, expected);
    Ok(())
}
