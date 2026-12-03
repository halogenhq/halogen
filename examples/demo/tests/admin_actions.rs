//! Record actions (P8): the typed `Publish` action on posts, its endpoint and its write event.

use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::events::{ActionRan, FieldChange};
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn the_list_offers_the_record_actions(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    app.halogen()
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.0.name", "publish")
        .equals("resource.table.recordActions.0.label", "Publish")
        .equals("resource.table.recordActions.0.icon", "send")
        .equals("resource.table.recordActions.0.requiresConfirmation", true)
        .equals("resource.table.recordActions.0.schema.0.name", "published_at")
        .equals("resource.table.recordActions.0.schema.0.label", "Publish at");
    Ok(())
}

#[laravel::test]
async fn publishing_a_draft_writes_it_and_dispatches_action_ran(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann, title: "Draft" }).await?;
    let events = event::fake();

    app.halogen()
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as(&ann)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .flash("toast.title", "Published.")
        .flash("toast.status", "success")
        .flash("toast.duration", "persistent")
        .flash("toast.actions.0.label", "View post");
    let published = Post::find_or_fail(post.id).await?;
    assert!(published.published && published.published_at.is_some());
    assert_write_event::<ActionRan>(&events, |event| {
        event.panel == "/admin"
            && event.resource == "posts"
            && event.key == json!(post.id)
            && event.actor == json!(ann.id)
            && event.action == "publish"
            && event.change("published")
                == Some(&FieldChange {
                    field: "published".into(),
                    old: json!(false),
                    new: json!(true),
                })
    });
    Ok(())
}

#[laravel::test]
async fn the_modal_input_is_validated_and_typed(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let post = create!(Post::factory() { user: &ann }).await?;
    let url = format!("/admin/posts/{}/actions/publish", post.id);

    app.post(&url)
        .json(json!({ "published_at": "next week" }))
        .acting_as(&ann)
        .await
        .assert_unprocessable()
        .assert_invalid(&["published_at"]);
    assert!(!Post::find_or_fail(post.id).await?.published);

    let at: Timestamp = "2026-12-02T10:30:00Z".parse().unwrap();
    app.halogen()
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: Some(at) })
        .acting_as(&ann)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.published_at, Some(at));
    Ok(())
}

#[laravel::test]
async fn a_record_that_does_not_offer_the_action_forbids_it(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let bobs = create!(Post::factory() { user: &bob }).await?;
    let published = create!(Post::factory().published() { user: &ann }).await?;
    let events = event::fake();

    // The policy denies Ann Bob's post, and the action hides itself on a published one.
    for key in [bobs.id, published.id] {
        app.halogen()
            .call_action::<PostResource, Publish>(key, PublishInput { published_at: None })
            .acting_as(&ann)
            .await
            .assert_forbidden();
    }
    assert!(!Post::find_or_fail(bobs.id).await?.published);
    events.assert_not_dispatched::<ActionRan>();
    Ok(())
}

#[laravel::test]
async fn an_unknown_action_or_a_record_outside_the_scope_is_missing(app: Application) -> laravel::Result<()> {
    let ann = create!(User::factory() { email: "ann@author.test" }).await?;
    let bob = User::factory().create().await?;
    let anns = create!(Post::factory() { user: &ann }).await?;
    let bobs = create!(Post::factory() { user: &bob }).await?;

    app.post(format!("/admin/posts/{}/actions/unpublish", anns.id))
        .json(json!({}))
        .acting_as(&ann)
        .await
        .assert_not_found();
    app.halogen()
        .call_action::<PostResource, Publish>(bobs.id, PublishInput { published_at: None })
        .acting_as(&ann)
        .await
        .assert_not_found();
    Ok(())
}
