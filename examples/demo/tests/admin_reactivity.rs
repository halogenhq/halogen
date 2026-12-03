use app::admin::resources::{AnnouncementResource, PostResource};
use app::models::{Announcement, Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn the_post_form_shows_published_at_only_while_published(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    assert_eq!(
        create.form_field("published_at")["visibleWhen"],
        json!({ "op": "isTrue", "field": "published" })
    );
    assert!(create.form_field("published").get("visibleWhen").is_none());
    create.assert_form_field_hidden("published_at");

    let published = create!(Post::factory().published() { user: &author }).await?;
    app.halogen()
        .edit::<PostResource>(published.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_form_field_visible("published_at");
    Ok(())
}

#[laravel::test]
async fn a_create_ignores_and_drops_a_hidden_field(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let store = |published: bool, published_at: &str| {
        app.halogen()
            .store_raw::<PostResource>(json!({
                "user_id": author.id,
                "title": if published { "Live" } else { "Draft" },
                "published": published,
                "published_at": published_at,
            }))
            .acting_as(&author)
    };

    store(false, "not a timestamp").await.assert_redirect_contains("/edit");
    let draft = Post::first_where(Post::title.eq("Draft"))
        .await?
        .expect("the draft was created");
    assert!(!draft.published);
    assert_eq!(draft.published_at, None, "a hidden field isn't written");

    store(true, "not a timestamp")
        .await
        .assert_unprocessable()
        .assert_invalid(&["published_at"]);
    store(true, "2026-12-02T10:00:00Z")
        .await
        .assert_redirect_contains("/edit");
    let live = Post::first_where(Post::title.eq("Live"))
        .await?
        .expect("the post was created");
    let at: Timestamp = "2026-12-02T10:00:00Z".parse().expect("a valid timestamp");
    assert_eq!(live.published_at, Some(at));
    Ok(())
}

#[laravel::test]
async fn an_update_keeps_the_value_of_a_hidden_field(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = create!(Post::factory().published() { user: &author }).await?;
    let at = Post::find_or_fail(post.id).await?.published_at;
    assert!(at.is_some(), "a published post has a date");

    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Unpublished")
                .set(Post::published, false)
                .set(Post::published_at, None),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    let unpublished = Post::find_or_fail(post.id).await?;
    assert!(!unpublished.published);
    assert_eq!(
        unpublished.published_at, at,
        "the hidden field submits nothing, so the record keeps its value"
    );

    app.halogen()
        .update_raw::<PostResource>(
            post.id,
            json!({ "title": "Unpublished", "published": false, "published_at": "tomorrow" }),
        )
        .acting_as(&author)
        .submitted_from(&app.halogen().edit_url::<PostResource>(post.id))
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));

    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Republished")
                .set(Post::published, true)
                .set(Post::published_at, None),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    let republished = Post::find_or_fail(post.id).await?;
    assert!(republished.published);
    assert_eq!(republished.published_at, None, "a shown field writes its value");
    Ok(())
}

#[laravel::test]
async fn a_create_disables_a_field_by_the_default_of_a_field_it_leaves_out(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.halogen()
        .store::<AnnouncementResource>(
            FormData::new()
                .set(Announcement::title, "For everyone")
                .set(Announcement::team, "Ops")
                .set(Announcement::pinned, false),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let everyone = Announcement::first_where(Announcement::title.eq("For everyone"))
        .await?
        .expect("the announcement was created");
    assert_eq!(everyone.audience, "everyone", "the audience has its default");
    assert_eq!(
        everyone.team, None,
        "the default disables the team, so it isn't written"
    );

    app.halogen()
        .store::<AnnouncementResource>(
            FormData::new()
                .set(Announcement::title, "For Ops")
                .set(Announcement::audience, "team")
                .set(Announcement::team, "Ops")
                .set(Announcement::pinned, false),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let ops = Announcement::first_where(Announcement::title.eq("For Ops"))
        .await?
        .expect("the announcement was created");
    assert_eq!(ops.team.as_deref(), Some("Ops"));

    app.halogen()
        .create::<AnnouncementResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_form_field_disabled("team");
    app.halogen()
        .edit::<AnnouncementResource>(ops.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_form_field_enabled("team");
    Ok(())
}

#[laravel::test]
async fn a_create_requires_a_field_by_the_default_of_a_field_it_leaves_out(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let store = |input| app.halogen().store::<AnnouncementResource>(input).acting_as(&admin);
    let until: Timestamp = "2026-12-31T00:00:00Z".parse().expect("a valid timestamp");

    store(FormData::new().set(Announcement::title, "Pinned"))
        .await
        .assert_unprocessable()
        .assert_invalid(&["pinned_until"]);
    app.assert_database_missing("announcements", json!({ "title": "Pinned" }))
        .await;

    store(
        FormData::new()
            .set(Announcement::title, "Pinned")
            .set(Announcement::pinned_until, until),
    )
    .await
    .assert_redirect_contains("/edit");
    let pinned = Announcement::first_where(Announcement::title.eq("Pinned"))
        .await?
        .expect("the announcement was created");
    assert!(pinned.pinned, "the toggle has its default");
    assert_eq!(pinned.pinned_until, Some(until));

    store(
        FormData::new()
            .set(Announcement::title, "Unpinned")
            .set(Announcement::pinned, false),
    )
    .await
    .assert_redirect_contains("/edit");
    Ok(())
}

#[laravel::test]
async fn an_update_disables_a_field_by_the_stored_value_of_a_field_it_leaves_out(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let announcement = Announcement::create().title("For everyone").await?;
    let update = |input| {
        app.halogen()
            .update::<AnnouncementResource>(announcement.id, input)
            .acting_as(&admin)
    };

    // `title` is required on both pages, so the smallest valid update sends it with `team`.
    update(
        FormData::new()
            .set(Announcement::title, "Still for everyone")
            .set(Announcement::team, "Ops"),
    )
    .await
    .assert_redirect_to(format!("/admin/announcements/{}/edit", announcement.id));
    let everyone = Announcement::find_or_fail(announcement.id).await?;
    assert_eq!(everyone.title, "Still for everyone");
    assert_eq!(everyone.audience, "everyone", "the stored audience isn't written back");
    assert_eq!(
        everyone.team, None,
        "the stored audience disables the team, so it isn't written"
    );

    update(
        FormData::new()
            .set(Announcement::title, "For Ops")
            .set(Announcement::audience, "team")
            .set(Announcement::team, "Ops"),
    )
    .await
    .assert_redirect_to(format!("/admin/announcements/{}/edit", announcement.id));
    let ops = Announcement::find_or_fail(announcement.id).await?;
    assert_eq!((ops.audience.as_str(), ops.team.as_deref()), ("team", Some("Ops")));
    Ok(())
}

#[laravel::test]
async fn an_update_requires_a_field_by_the_stored_value_of_a_field_it_leaves_out(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let announcement = Announcement::create().title("Pinned").pinned(true).await?;
    let update = |input| {
        app.halogen()
            .update::<AnnouncementResource>(announcement.id, input)
            .acting_as(&admin)
    };
    let until: Timestamp = "2026-12-31T00:00:00Z".parse().expect("a valid timestamp");

    update(FormData::new().set(Announcement::title, "Renamed"))
        .await
        .assert_unprocessable()
        .assert_invalid(&["pinned_until"]);
    assert_eq!(Announcement::find_or_fail(announcement.id).await?.title, "Pinned");

    update(
        FormData::new()
            .set(Announcement::title, "Renamed")
            .set(Announcement::pinned_until, until),
    )
    .await
    .assert_redirect_to(format!("/admin/announcements/{}/edit", announcement.id));
    let renamed = Announcement::find_or_fail(announcement.id).await?;
    assert!(renamed.pinned, "the stored value isn't written back, and stays");
    assert_eq!(renamed.title, "Renamed");

    update(
        FormData::new()
            .set(Announcement::title, "Unpinned")
            .set(Announcement::pinned, false),
    )
    .await
    .assert_redirect_to(format!("/admin/announcements/{}/edit", announcement.id));
    assert!(!Announcement::find_or_fail(announcement.id).await?.pinned);
    Ok(())
}
