//! The resources' query scope, the View page, and the write's transaction and hooks (P22).

use app::admin::resources::{MAX_DRAFTS, PostResource, UserResource};
use app::models::{Post, User};
use halogen::RecordAbility;
use halogen::Status;
use halogen::action::{DeleteAction, DeleteBulkAction, EditAction};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn authors_reach_only_their_own_posts(app: Application) -> laravel::Result<()> {
    let ann = create!(User::factory() { email: "ann@author.test" }).await?;
    let bob = User::factory().create().await?;
    let anns = create!(Post::factory() { user: &ann }).await?;
    let bobs = create!(Post::factory() { user: &bob }).await?;
    let bobs_published = create!(Post::factory().published() { user: &bob }).await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .assert_can_see_table_records([anns.id])
        .assert_can_not_see_table_records([bobs.id, bobs_published.id]);
    app.halogen()
        .index::<PostResource>()
        .acting_as(&bob)
        .await
        .assert_halogen()
        .assert_can_see_table_records([anns.id, bobs.id, bobs_published.id]);

    // Outside the scope, a post is missing rather than forbidden, even where the policy allows it. A
    // write says so in a toast on the page it came from.
    let panel = app.halogen();
    for request in [
        panel.show::<PostResource>(bobs_published.id),
        panel.edit::<PostResource>(bobs.id),
        panel.call_action::<PostResource, DeleteAction>(bobs.id, ()),
    ] {
        request.acting_as(&ann).await.assert_not_found();
    }
    panel
        .update::<PostResource>(bobs.id, FormData::new().set(Post::title, "Taken over"))
        .acting_as(&ann)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The record no longer exists, so nothing was saved.");

    app.halogen()
        .call_bulk_action::<PostResource, DeleteBulkAction>([bobs.id, anns.id], ())
        .acting_as(&ann)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 1.");
    app.assert_database_has("posts", json!({ "id": bobs.id })).await;
    app.assert_database_missing("posts", json!({ "id": anns.id })).await;

    let ann_draft = create!(Post::factory() { user: &ann }).await?;
    app.halogen()
        .call_bulk_action_on_matching::<PostResource, DeleteBulkAction>(())
        .acting_as(&ann)
        .from("/admin/posts")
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
async fn relationship_options_keep_to_the_related_resources_scope(app: Application) -> laravel::Result<()> {
    let ann = create!(User::factory() { name: "Ann Author", email: "ann@author.test" }).await?;
    let bob = create!(User::factory() { name: "Bob Editor" }).await?;

    let options = app
        .halogen()
        .options::<PostResource>("user_id")
        .acting_as(&ann)
        .await
        .json();
    assert_eq!(options, json!([{ "value": ann.id.to_string(), "label": "Ann Author" }]));

    let options = app
        .halogen()
        .search("Bob")
        .options::<PostResource>("user_id")
        .acting_as(&bob)
        .await
        .json();
    assert_eq!(options, json!([{ "value": bob.id.to_string(), "label": "Bob Editor" }]));

    app.halogen()
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals("resource.table.filters.2.name", "user")
        .equals(
            "resource.table.filters.2.options",
            json!({ ann.id.to_string(): "Ann Author" }),
        );
    app.halogen()
        .index::<PostResource>()
        .acting_as(&bob)
        .await
        .assert_halogen()
        .equals(&format!("resource.table.filters.2.options.{}", ann.id), "Ann Author")
        .equals(&format!("resource.table.filters.2.options.{}", bob.id), "Bob Editor");

    app.halogen()
        .index::<UserResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .assert_can_see_table_records([ann.id])
        .assert_can_not_see_table_records([bob.id]);
    Ok(())
}

#[laravel::test]
async fn the_view_page_shows_a_record_the_user_may_view(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let published = create!(Post::factory().published() { user: &bob, title: "Bob's news" }).await?;
    let draft = create!(Post::factory() { user: &bob }).await?;
    let own = create!(Post::factory() { user: &ann }).await?;

    app.halogen()
        .show::<PostResource>(published.id)
        .acting_as(&ann)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Resources/View")
        .resource("posts")
        .equals("record.id", published.id)
        .equals("record.title", "Bob's news")
        .equals("headerActions.0.name", "edit")
        .assert_record_action_hidden::<EditAction>(published.id);
    app.halogen()
        .show::<PostResource>(own.id)
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals(
            "actionStates",
            json!({ "edit": { "url": format!("http://localhost/admin/posts/{}/edit", own.id) } }),
        );

    // The policy's `view` decides, not `update`: another's draft is neither.
    app.halogen()
        .show::<PostResource>(draft.id)
        .acting_as(&ann)
        .await
        .assert_forbidden();
    app.halogen()
        .edit::<PostResource>(published.id)
        .acting_as(&ann)
        .await
        .assert_forbidden();
    app.halogen()
        .show::<PostResource>("not-a-key")
        .acting_as(&ann)
        .await
        .assert_not_found();

    // The list tells which rows open on the View page rather than the edit page.
    app.halogen()
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .assert_record_allowed(RecordAbility::View, published.id)
        .assert_record_forbidden(RecordAbility::Update, published.id)
        .assert_record_forbidden(RecordAbility::View, draft.id)
        .equals(&format!("can.{}", draft.id), Vec::<&str>::new())
        .equals(&format!("can.{}", own.id), ["view", "update", "delete"]);

    // Without a `view` method, the policy's `update` opens the View page.
    let locked = create!(User::factory() { email: "lee@locked.test" }).await?;
    app.halogen()
        .show::<UserResource>(bob.id)
        .acting_as(&ann)
        .await
        .assert_halogen()
        .component("Halogen/Resources/View")
        .equals("record.email", &bob.email);
    app.halogen()
        .show::<UserResource>(locked.id)
        .acting_as(&ann)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_failing_after_save_rolls_the_write_back(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    create!(Post::factory() { user: &ann, title: "Taken" }).await?;
    let post = create!(Post::factory() { user: &ann, title: "Mine" }).await?;
    let edit = app.halogen().edit_url::<PostResource>(post.id);

    // The model's `updating` hook rewrites the slug inside the transaction, which `after_save`
    // then finds taken: the update, slug and all, rolls back.
    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Taken"))
        .acting_as(&ann)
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
        .store::<PostResource>(FormData::new().set(Post::user_id, ann.id).set(Post::title, "Taken"))
        .acting_as(&ann)
        .from("/admin/posts/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Danger,
            "Another post already has the address \"taken\". Choose another title.",
        );
    assert_eq!(Post::query().filter(Post::title.eq("Taken")).count().await?, 1);

    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Fresh"))
        .acting_as(&ann)
        .await
        .assert_redirect_to(&edit);
    assert_eq!(Post::find_or_fail(post.id).await?.slug, "fresh");
    Ok(())
}

#[laravel::test]
async fn before_hooks_halt_the_write(app: Application) -> laravel::Result<()> {
    let ann = create!(User::factory() { email: "ann@author.test" }).await?;
    Post::factory()
        .for_(Post::user, &ann)
        .count(MAX_DRAFTS as usize)
        .create()
        .await?;
    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, ann.id)
                .set(Post::title, "One too many"),
        )
        .acting_as(&ann)
        .from("/admin/posts/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Danger,
            &format!("You have {MAX_DRAFTS} drafts. Publish or delete one before starting another."),
        );
    app.assert_database_missing("posts", json!({ "title": "One too many" }))
        .await;

    let published = create!(Post::factory().published() { user: &ann, title: "Out" }).await?;
    app.halogen()
        .update::<PostResource>(published.id, FormData::new().set(Post::title, "Edited"))
        .acting_as(&ann)
        .from(&app.halogen().edit_url::<PostResource>(published.id))
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "An editor changes a post once it's published.");
    assert_eq!(Post::find_or_fail(published.id).await?.title, "Out");
    Ok(())
}

#[laravel::test]
async fn a_relationship_select_writes_only_a_record_of_the_related_resources_scope(
    app: Application,
) -> laravel::Result<()> {
    let ann = create!(User::factory() { name: "Ann Author", email: "ann@author.test" }).await?;
    let bob = create!(User::factory() { name: "Bob Editor" }).await?;
    let anns = create!(Post::factory() { user: &ann, title: "Mine" }).await?;

    // Ann reaches only her own user, so Bob, who exists, is no reviewer she may choose.
    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, ann.id)
                .set(Post::title, "Reviewed by Bob")
                .set(Post::reviewer_id, bob.id),
        )
        .acting_as(&ann)
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("reviewer_id", "The selected reviewer is invalid.")]);
    app.assert_database_missing("posts", json!({ "title": "Reviewed by Bob" }))
        .await;
    app.halogen()
        .update::<PostResource>(
            anns.id,
            FormData::new()
                .set(Post::title, "Edited")
                .set(Post::reviewer_id, bob.id),
        )
        .acting_as(&ann)
        .submitted_from(&app.halogen().edit_url::<PostResource>(anns.id))
        .await
        .assert_redirect_back_with_errors(&["reviewer_id"]);
    let reloaded = Post::find_or_fail(anns.id).await?;
    assert_eq!((reloaded.title.as_str(), reloaded.reviewer_id), ("Mine", None));

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, ann.id)
                .set(Post::title, "Reviewed by Ann")
                .set(Post::reviewer_id, ann.id),
        )
        .acting_as(&ann)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "Reviewed by Ann", "reviewer_id": ann.id }))
        .await;

    // An editor reaches every user.
    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, bob.id)
                .set(Post::title, "Reviewed by Ann too")
                .set(Post::reviewer_id, ann.id),
        )
        .acting_as(&bob)
        .await
        .assert_redirect_contains("/edit");
    let bobs = Post::first_where(Post::title.eq("Reviewed by Ann too"))
        .await?
        .expect("created");
    assert_eq!(bobs.reviewer_id, Some(ann.id));
    let edit = app.halogen().edit_url::<PostResource>(bobs.id);
    app.halogen()
        .update::<PostResource>(
            bobs.id,
            FormData::new()
                .set(Post::title, "Reviewed by Bob")
                .set(Post::reviewer_id, bob.id),
        )
        .acting_as(&bob)
        .await
        .assert_redirect_to(&edit);
    assert_eq!(Post::find_or_fail(bobs.id).await?.reviewer_id, Some(bob.id));
    Ok(())
}

#[laravel::test]
async fn an_update_keeps_a_relationship_outside_the_users_scope(app: Application) -> laravel::Result<()> {
    let ann = create!(User::factory() { email: "ann@author.test" }).await?;
    let bob = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann, title: "Mine", reviewer_id: Some(bob.id) }).await?;
    let edit = app.halogen().edit_url::<PostResource>(post.id);

    // The edit page sends back the reviewer an editor chose, which Ann can't choose herself.
    for reviewer in [json!(bob.id), json!(bob.id.to_string())] {
        app.halogen()
            .update_raw::<PostResource>(post.id, json!({ "title": "Edited", "reviewer_id": reviewer }))
            .acting_as(&ann)
            .await
            .assert_redirect_to(&edit);
    }
    let reloaded = Post::find_or_fail(post.id).await?;
    assert_eq!(
        (reloaded.title.as_str(), reloaded.reviewer_id),
        ("Edited", Some(bob.id))
    );

    // Once cleared, the reviewer is no longer hers to keep.
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Edited").set(Post::reviewer_id, None),
        )
        .acting_as(&ann)
        .await
        .assert_redirect_to(&edit);
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Edited")
                .set(Post::reviewer_id, bob.id),
        )
        .acting_as(&ann)
        .await
        .assert_unprocessable()
        .assert_invalid(&["reviewer_id"]);
    assert_eq!(Post::find_or_fail(post.id).await?.reviewer_id, None);
    Ok(())
}
