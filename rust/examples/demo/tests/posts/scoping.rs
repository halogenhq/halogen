//! What each role reaches: writers their own posts, contributors no View page, and the hooks and
//! transaction around a post's write.

use app::admin::resources::PostResource;
use app::models::{Category, Post, Role, User};
use halogen::action::{DeleteAction, DeleteBulkAction, EditAction};
use halogen::testing::prelude::*;
use halogen::{RecordAbility, Status};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::edit_of;
use crate::support::ActingAsStaff;
use crate::support::{Masthead, draft, forge, new_post};

#[laravel::test]
async fn writers_reach_only_their_own_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let bob = User::factory().has(User::publications, &forge).create().await?;
    let anns = draft(&ann, "Ann's").await?;
    let bobs = draft(&bob, "Bob's").await?;
    let bobs_published = create!(Post::factory().published() { user: &bob })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&ann)
        .await
        .assert_halogen()
        .assert_can_see_table_records([anns.id])
        .assert_can_not_see_table_records([bobs.id, bobs_published.id]);
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&bob)
        .await
        .assert_halogen()
        .assert_can_see_table_records([anns.id, bobs.id, bobs_published.id]);

    // Outside the scope, a post is missing rather than forbidden, even where the policy allows it. A
    // write says so in a toast on the page it came from.
    let panel = app.halogen().tenant(&forge);
    for request in [
        panel.show::<PostResource>(bobs_published.id),
        panel.edit::<PostResource>(bobs.id),
        panel.call_action::<PostResource, DeleteAction>(bobs.id, ()),
    ] {
        request.acting_as_staff(&ann).await.assert_not_found();
    }
    panel
        .update::<PostResource>(bobs.id, edit_of(&bobs).set(Post::title, "Taken over"))
        .acting_as_staff(&ann)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The record no longer exists, so nothing was saved.");

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<PostResource, DeleteBulkAction>([bobs.id, anns.id], ())
        .acting_as_staff(&ann)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 1.");
    app.assert_database_has("posts", json!({ "id": bobs.id })).await;
    app.assert_database_missing("posts", json!({ "id": anns.id })).await;

    let ann_draft = draft(&ann, "Ann's next").await?;
    app.halogen()
        .tenant(&forge)
        .call_bulk_action_on_matching::<PostResource, DeleteBulkAction>(())
        .acting_as_staff(&ann)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted 1.");
    app.assert_database_missing("posts", json!({ "id": ann_draft.id }))
        .await;
    app.assert_database_has("posts", json!({ "id": bobs.id })).await;
    Ok(())
}

#[laravel::test]
async fn each_role_writes_what_the_role_matrix_lets_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    let author = &masthead.author;
    let post = draft(author, "The author's").await?;

    let rows = app
        .halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&masthead.viewer)
        .await
        .assert_halogen();
    rows.assert_record_allowed(RecordAbility::View, post.id)
        .assert_record_forbidden(RecordAbility::Update, post.id)
        .assert_record_forbidden(RecordAbility::Delete, post.id);

    for (role, user) in masthead.members() {
        let creates = app
            .halogen()
            .tenant(&forge)
            .store::<PostResource>(new_post(user, &format!("By the {role:?}")))
            .acting_as_staff(user)
            .from("/admin/forge/posts/create")
            .await;
        match role {
            // A denied write goes back to its page with the denial as a toast.
            Role::Moderator | Role::Viewer => creates.assert_redirect_to("/admin/forge/posts/create"),
            _ => creates.assert_redirect_contains("/edit"),
        };
        let edits = app
            .halogen()
            .tenant(&forge)
            .edit::<PostResource>(post.id)
            .acting_as_staff(user)
            .await;
        match role {
            Role::Admin | Role::Editor | Role::Author => edits.assert_ok(),
            // The post is outside a contributor's scope, and the others write no post.
            Role::Contributor => edits.assert_not_found(),
            Role::Moderator | Role::Viewer => edits.assert_forbidden(),
        };
    }
    Ok(())
}

#[laravel::test]
async fn the_view_page_shows_a_post_to_all_but_contributors(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = User::factory()
        .has(User::publications, &forge)
        .viewer()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let published = create!(Post::factory().published() { user: &editor, title: "The news" })
        .recycle(&forge)
        .await?;
    let own = draft(&contributor, "Mine").await?;

    app.halogen()
        .tenant(&forge)
        .show::<PostResource>(published.id)
        .acting_as_staff(&viewer)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Resources/View")
        .resource::<PostResource>()
        .equals("record.id", published.id)
        .equals("record.title", "The news")
        .assert_header_action_hidden::<EditAction>()
        .assert_record_action_hidden::<EditAction>(published.id);
    app.halogen()
        .tenant(&forge)
        .show::<PostResource>(published.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_header_action_visible::<EditAction>()
        .equals(
            "actionStates.edit",
            json!({ "url": format!("http://localhost/admin/forge/posts/{}/edit", published.id) }),
        );

    // A contributor's own post opens on its edit page, never on the View page, which would show its
    // licensed cover.
    app.halogen()
        .tenant(&forge)
        .show::<PostResource>(own.id)
        .acting_as_staff(&contributor)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(published.id)
        .acting_as_staff(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .show::<PostResource>("not-a-key")
        .acting_as_staff(&viewer)
        .await
        .assert_not_found();

    // The list tells which rows open on the View page rather than the edit page.
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&viewer)
        .await
        .assert_halogen()
        .assert_record_allowed(RecordAbility::View, published.id)
        .assert_record_forbidden(RecordAbility::Update, published.id)
        .equals(&format!("can.{}", own.id), ["view"]);
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_staff(&contributor)
        .await
        .assert_halogen()
        .assert_record_forbidden(RecordAbility::View, own.id)
        .equals(&format!("can.{}", own.id), ["update", "delete"]);
    Ok(())
}

#[laravel::test]
async fn a_failing_after_save_rolls_the_write_back(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    draft(&editor, "Taken").await?;
    let post = draft(&editor, "Mine").await?;
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);

    // The model's `updating` hook rewrites the slug inside the transaction, which `after_save` then
    // finds taken: the update, slug and all, rolls back.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Taken"))
        .acting_as_staff(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_notified(
            Status::Danger,
            "Another post already has the address \"taken\". Choose another title.",
        );
    let reloaded = Post::find_or_fail(post.id).await?;
    assert_eq!((reloaded.title.as_str(), reloaded.slug.as_str()), ("Mine", "mine"));

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&editor, "Taken"))
        .acting_as_staff(&editor)
        .from("/admin/forge/posts/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Danger,
            "Another post already has the address \"taken\". Choose another title.",
        );
    assert_eq!(Post::query().filter(Post::title.eq("Taken")).count().await?, 1);

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Fresh"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(&edit);
    assert_eq!(Post::find_or_fail(post.id).await?.slug, "fresh");
    Ok(())
}

#[laravel::test]
async fn before_hooks_halt_the_write(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    Post::factory()
        .for_(Post::user, &author)
        .count(PostResource::MAX_DRAFTS as usize)
        .recycle(&forge)
        .create()
        .await?;
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "One too many"))
        .acting_as_staff(&author)
        .from("/admin/forge/posts/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Danger,
            &format!(
                "You have {} drafts. Publish or delete one before starting another.",
                PostResource::MAX_DRAFTS
            ),
        );
    app.assert_database_missing("posts", json!({ "title": "One too many" }))
        .await;

    // The cap holds writers alone: an editor's drafts are the magazine's own.
    Post::factory()
        .for_(Post::user, &editor)
        .count(PostResource::MAX_DRAFTS as usize)
        .recycle(&forge)
        .create()
        .await?;
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&editor, "One more"))
        .acting_as_staff(&editor)
        .from("/admin/forge/posts/create")
        .await
        .assert_redirect_contains("/edit");

    // Writers can't change a published post; an editor can.
    let published = create!(Post::factory().published() { user: &author, title: "Out" })
        .recycle(&forge)
        .await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            published.id,
            edit_of(&published)
                .set(Post::title, "Edited")
                .set(Post::excerpt, "Out now"),
        )
        .acting_as_staff(&author)
        .from(&app.halogen().tenant(&forge).edit_url::<PostResource>(published.id))
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "An editor changes a post once it's published.");
    assert_eq!(Post::find_or_fail(published.id).await?.title, "Out");
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            published.id,
            edit_of(&published)
                .set(Post::title, "Edited")
                .set(Post::excerpt, "Out now"),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(app.halogen().tenant(&forge).edit_url::<PostResource>(published.id));
    assert_eq!(Post::find_or_fail(published.id).await?.title, "Edited");
    Ok(())
}

#[laravel::test]
async fn an_editor_files_a_contributors_post(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let news = Category::create()
        .publication_id(forge.id)
        .name("News")
        .slug("news")
        .await?;
    let tutorials = Category::create()
        .publication_id(forge.id)
        .name("Tutorials")
        .slug("tutorials")
        .await?;
    let filed = create!(Post::factory() { user: &contributor, title: "Filed", category_id: news.id })
        .recycle(&forge)
        .await?;
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(filed.id);

    // Contributors list no categories, so they see the category an editor chose and change none.
    app.halogen()
        .tenant(&forge)
        .options::<PostResource>("category_id")
        .acting_as_staff(&contributor)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(filed.id)
        .acting_as_staff(&contributor)
        .await
        .assert_halogen()
        .assert_form_field_read_only("category_id")
        .assert_form_field_read_only("subcategory_id")
        .equals("record.category_id", news.id);
    for category in [json!(tutorials.id), json!(null)] {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(filed.id, json!({ "title": "Edited", "category_id": category }))
            .acting_as_staff(&contributor)
            .await
            .assert_redirect_to(&edit);
    }
    let reloaded = Post::find_or_fail(filed.id).await?;
    assert_eq!(
        (reloaded.title.as_str(), reloaded.category_id),
        ("Edited", Some(news.id))
    );
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&contributor, "Pitched").set(Post::category_id, news.id))
        .acting_as_staff(&contributor)
        .await
        .assert_redirect_contains("/edit");
    let pitched = Post::first_where(Post::title.eq("Pitched")).await?.expect("created");
    assert_eq!(pitched.category_id, None);

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(pitched.id, edit_of(&pitched).set(Post::category_id, tutorials.id))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    assert_eq!(Post::find_or_fail(pitched.id).await?.category_id, Some(tutorials.id));
    Ok(())
}

#[laravel::test]
async fn a_contributor_publishes_nothing_through_the_form(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let pitched = draft(&contributor, "Pitched").await?;
    let forged = |title: &str| json!({ "title": title, "excerpt": "Out", "published": true, "published_at": "2026-12-02T10:00:00Z" });

    // An editor publishes a contributor's post: its publishing fields are read-only to them, and a
    // forged request writes neither, on create or on update.
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(pitched.id)
        .acting_as_staff(&contributor)
        .await
        .assert_halogen()
        .assert_form_field_read_only("published")
        .assert_form_field_read_only("published_at");
    let mut create = forged("Forged on create");
    create["user_id"] = json!(contributor.id);
    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(create)
        .acting_as_staff(&contributor)
        .await
        .assert_redirect_contains("/edit");
    app.halogen()
        .tenant(&forge)
        .update_raw::<PostResource>(pitched.id, forged("Forged on update"))
        .acting_as_staff(&contributor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Post saved");
    for title in ["Forged on create", "Forged on update"] {
        let post = Post::first_where(Post::title.eq(title)).await?.expect("written");
        assert!(
            !post.published && post.published_at.is_none(),
            "{title} stays unpublished"
        );
    }

    // An author publishes their own post from the form.
    let own = draft(&author, "Own").await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(own.id, edit_of(&own).set(Post::published, true))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    assert!(Post::find_or_fail(own.id).await?.published);
    Ok(())
}
