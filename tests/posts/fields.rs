//! Each field of the post form: what it tells the page, what it writes and what it refuses.

use app::admin::actions::PublishNow;
use app::admin::resources::PostResource;
use app::models::{Post, Stage, User, Visibility};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil};
use serde_json::Value;

use crate::edit_of;
use crate::support::new_post;
use crate::support::{ActingAsStaff, forge};

async fn create_page(app: &Application, user: &User) -> AssertableHalogenPage {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(user)
        .await
        .assert_halogen()
}

/// Every layout of the page's form, inside other layouts or not, in the form's order.
fn layouts(page: &AssertableHalogenPage) -> Vec<Value> {
    fn walk(components: &[Value], found: &mut Vec<Value>) {
        for component in components {
            if let Some(children) = component["children"].as_array() {
                found.push(component.clone());
                walk(children, found);
            }
        }
    }
    let mut found = Vec::new();
    let components = page.prop("resource.form.components").and_then(Value::as_array);
    walk(components.expect("the form's components"), &mut found);
    found
}

#[laravel::test]
async fn the_title_is_required_and_at_most_255_characters(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    let title = page.form_field("title");
    assert_eq!(title["component"], "TextInput");
    assert_eq!(title["required"], true);
    assert_eq!(title["maxLength"], 255);
    assert_eq!(title["autofocus"], true);
    assert!(title.get("type").is_none());

    let too_long = app
        .halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, &"x".repeat(256)))
        .acting_as_staff(&author)
        .submitted_from("/admin/forge/posts/create")
        .await;
    too_long
        .assert_redirect_back_with_errors(&["title"])
        .assert_invalid_messages(&[("title", "255")]);
    app.halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&author)
        .with_cookies_from(&too_long)
        .await
        .assert_halogen()
        .resource::<PostResource>()
        .assert_has_form_errors([Post::title]);

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, &"x".repeat(255)))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    assert!(Post::first_where(Post::title.eq("x".repeat(255))).await?.is_some());

    // The title is trimmed before it is validated, so whitespace alone is no title, and the spaces
    // around one aren't stored.
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, " \t "))
        .acting_as_staff(&author)
        .submitted_from("/admin/forge/posts/create")
        .await
        .assert_redirect_back_with_errors(&["title"]);
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "  Rust at the edge "))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    assert!(Post::first_where(Post::title.eq("Rust at the edge")).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn the_excerpt_is_a_nullable_textarea_that_a_ready_post_needs(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    let excerpt = page.form_field("excerpt");
    assert_eq!(excerpt["component"], "Textarea");
    assert_eq!(excerpt["nullable"], true);
    assert_eq!(excerpt["maxLength"], 500);
    assert_eq!(excerpt["columnSpan"], json!({ "default": "full" }));
    assert_eq!(excerpt["rows"], 3);
    assert_eq!(excerpt["autosize"], true);
    assert_eq!(
        excerpt["belowContent"],
        json!([{ "type": "characterCount" }]),
        "it counts toward its 500"
    );
    assert_eq!(
        excerpt["requiredWhen"],
        json!({ "op": "eq", "field": "stage", "value": "ready" })
    );

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Lines").set(Post::excerpt, "First line\nSecond line"))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Lines")).await?.expect("created");
    assert_eq!(post.excerpt.as_deref(), Some("First line\nSecond line"));

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Too long").set(Post::excerpt, "x".repeat(501)))
        .acting_as_staff(&author)
        .submitted_from("/admin/forge/posts/create")
        .await
        .assert_redirect_back_with_errors(&["excerpt"]);
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Ready").set(Post::stage, Stage::Ready))
        .acting_as_staff(&author)
        .await
        .assert_unprocessable()
        .assert_invalid(&["excerpt"]);
    app.assert_database_missing("posts", json!({ "title": "Too long" }))
        .await;
    app.assert_database_missing("posts", json!({ "title": "Ready" })).await;

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::excerpt, None))
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.excerpt, None);
    Ok(())
}

#[laravel::test]
async fn a_post_whose_stored_stage_is_ready_keeps_needing_its_excerpt(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &author, title: "Ready", stage: Stage::Ready, excerpt: None::<String> })
        .recycle(&forge)
        .await?;
    let update = |input| {
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(post.id, input)
            .acting_as_staff(&author)
    };

    update(FormData::new().set(Post::title, "Renamed"))
        .await
        .assert_unprocessable()
        .assert_invalid(&["excerpt"]);
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Ready");

    update(
        FormData::new()
            .set(Post::title, "Renamed")
            .set(Post::excerpt, "The teaser"),
    )
    .await
    .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    update(
        FormData::new()
            .set(Post::title, "Renamed")
            .set(Post::stage, Stage::Draft)
            .set(Post::excerpt, None),
    )
    .await
    .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!((post.stage, post.excerpt), (Stage::Draft, None));
    Ok(())
}

#[laravel::test]
async fn the_stage_is_one_of_the_workflows(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    let stage = page.form_field("stage");
    assert_eq!(stage["component"], "ToggleButtons");
    assert_eq!(
        stage["options"],
        json!([
            { "value": "pitch", "label": "Pitch" },
            { "value": "draft", "label": "Draft" },
            { "value": "in_review", "label": "In review" },
            { "value": "ready", "label": "Ready" },
        ])
    );
    // One enum gives the buttons their labels, colors and icons, as it gives the list's badges.
    assert_eq!(
        stage["colors"],
        json!({ "pitch": "gray", "draft": "gray", "in_review": "warning", "ready": "success" })
    );
    assert_eq!(
        stage["icons"],
        json!({ "pitch": "lightbulb", "draft": "pencil-line", "in_review": "scan-eye", "ready": "circle-check" })
    );
    assert_eq!(stage["default"], "draft");
    assert!(stage.get("multiple").is_none() && stage.get("nullable").is_none());

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Defaults"))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Defaults")).await?.expect("created");
    assert_eq!(post.stage, Stage::Draft);

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Reviewed").set(Post::stage, Stage::InReview))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Reviewed")).await?.expect("created");
    assert_eq!(post.stage, Stage::InReview);
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .equals("record.stage", "in_review");

    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    for stage in [json!("archived"), json!(null), json!(["in_review"])] {
        let rejected = app
            .halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(post.id, json!({ "title": "Reviewed", "stage": stage }))
            .acting_as_staff(&author)
            .submitted_from(&edit)
            .await;
        rejected.assert_redirect_back_with_errors(&["stage"]);
        app.halogen()
            .tenant(&forge)
            .edit::<PostResource>(post.id)
            .acting_as_staff(&author)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .has("errors.stage");
    }
    assert_eq!(Post::find_or_fail(post.id).await?.stage, Stage::InReview);
    Ok(())
}

#[laravel::test]
async fn the_published_toggle_writes_booleans_and_refuses_anything_else(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    let page = create_page(&app, &editor).await;
    let published = page.form_field("published");
    assert_eq!(published["component"], "Toggle");
    assert_eq!(published["label"], "Published");
    assert_eq!(published["required"], false);
    assert_eq!(published["default"], false);
    assert_eq!(
        (&published["onIcon"], &published["offIcon"]),
        (&json!("eye"), &json!("eye-off"))
    );
    assert_eq!(published["onColor"], "success");
    assert!(published.get("inline").is_none());

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&editor, "Switched on").set(Post::published, true))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "Switched on", "published": true }))
        .await;

    let post = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("record.published", true);
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::published, false))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert!(!Post::find_or_fail(post.id).await?.published);

    for invalid in [json!("on"), json!(1), json!(null)] {
        app.halogen()
            .tenant(&forge)
            .store_raw::<PostResource>(json!({ "user_id": editor.id, "title": "Not a boolean", "published": invalid }))
            .acting_as_staff(&editor)
            .submitted_from("/admin/forge/posts/create")
            .await
            .assert_redirect_back_with_errors(&["published"]);
    }
    app.assert_database_missing("posts", json!({ "title": "Not a boolean" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_publication_time_is_an_instant_after_the_founding(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    let page = create_page(&app, &editor).await;
    let picker = page.form_field("published_at");
    assert_eq!(picker["component"], "DateTimePicker");
    assert_eq!(picker["label"], "Published at");
    assert_eq!(picker["required"], false);
    assert_eq!(picker["minDate"], "2019-04-01");
    assert!(picker.get("withoutTime").is_none());

    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(json!({
            "user_id": editor.id,
            "title": "Scheduled",
            "published": true,
            "published_at": "2026-12-02T17:30:00+07:00",
        }))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Scheduled")).await?.expect("created");
    let at: Timestamp = "2026-12-02T10:30:00Z".parse().expect("a valid timestamp");
    assert_eq!(post.published_at, Some(at), "the offset is kept as the same instant");
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("record.published_at", "2026-12-02T10:30:00Z");

    let reschedule = |published_at: &str| {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(
                post.id,
                json!({ "title": post.title, "published": true, "published_at": published_at }),
            )
            .acting_as_staff(&editor)
    };
    for invalid in ["2026-12-02T10:30", "2026-12-02 10:30:00", "tomorrow"] {
        reschedule(invalid)
            .await
            .assert_unprocessable()
            .assert_invalid(&["published_at"]);
    }
    // Back-dated imports can't predate the magazine, on the newsroom's calendar: 23:00 on 31 March in Hanoi.
    reschedule("2019-03-31T16:00:00Z")
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("published_at", "2019-04-01")]);
    assert_eq!(Post::find_or_fail(post.id).await?.published_at, Some(at));

    // A post published without a date goes out now (`mutate_before_save`).
    let before = laravel::now().timestamp();
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post).set(Post::published, true).set(Post::published_at, None),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    let published_at = Post::find_or_fail(post.id).await?.published_at.expect("dated");
    assert!(published_at >= before, "published now");
    Ok(())
}

#[laravel::test]
async fn the_expiry_is_a_calendar_date(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    let expires = page.form_field("expires_on");
    assert_eq!(expires["component"], "DateTimePicker");
    assert_eq!(expires["withoutTime"], true);
    assert_eq!(expires["helperText"], "The last day the post is shown.");

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Expiring").set(Post::expires_on, civil::date(2026, 12, 31)))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Expiring")).await?.expect("created");
    assert_eq!(post.expires_on, Some(civil::date(2026, 12, 31)));
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .equals("record.expires_on", "2026-12-31");

    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    for invalid in ["2026-12-31T00:00:00Z", "31/12/2026", "2026-02-30"] {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(post.id, json!({ "title": post.title, "expires_on": invalid }))
            .acting_as_staff(&author)
            .submitted_from(&edit)
            .await
            .assert_redirect_back_with_errors(&["expires_on"]);
    }
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::expires_on, None))
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.expires_on, None);
    Ok(())
}

#[laravel::test]
async fn the_reading_time_is_a_number_of_minutes_within_bounds(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    let reading_time = page.form_field("reading_time");
    assert_eq!(
        (&reading_time["component"], &reading_time["type"]),
        (&json!("TextInput"), &json!("number"))
    );
    assert_eq!(
        (&reading_time["minValue"], &reading_time["maxValue"]),
        (&json!(1), &json!(600))
    );
    assert_eq!(reading_time["suffix"], "min");
    assert_eq!(
        (&reading_time["inputMode"], &reading_time["nullable"]),
        (&json!("numeric"), &json!(true))
    );

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Timed").set(Post::reading_time, 12))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Timed")).await?.expect("created");
    assert_eq!(post.reading_time, Some(12));
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .equals("record.reading_time", 12);

    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    for invalid in [json!(0), json!(601), json!(2.5), json!("soon")] {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(post.id, json!({ "title": post.title, "reading_time": invalid }))
            .acting_as_staff(&author)
            .submitted_from(&edit)
            .await
            .assert_redirect_back_with_errors(&["reading_time"]);
    }
    assert_eq!(Post::find_or_fail(post.id).await?.reading_time, Some(12));

    app.halogen()
        .tenant(&forge)
        .update_raw::<PostResource>(post.id, json!({ "title": post.title, "reading_time": "45" }))
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.reading_time, Some(45));
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::reading_time, None))
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.reading_time, None);
    Ok(())
}

#[laravel::test]
async fn editors_feature_a_post_with_a_checkbox(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    let page = create_page(&app, &editor).await;
    let featured = page.form_field("featured");
    assert_eq!(featured["component"], "Checkbox");
    assert_eq!(featured["label"], "Featured");
    assert_eq!(featured["required"], false);
    assert_eq!(featured["default"], false);
    assert_eq!(featured["helperText"], "Pin the post to the top of the home page.");
    assert!(featured.get("accepted").is_none());

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&editor, "Unchecked"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "Unchecked", "featured": false }))
        .await;
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&editor, "Checked").set(Post::featured, true))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Checked")).await?.expect("created");
    assert!(post.featured);
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("record.featured", true);

    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    for invalid in [json!("on"), json!(1), json!(null)] {
        let rejected = app
            .halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(post.id, json!({ "title": post.title, "featured": invalid }))
            .acting_as_staff(&editor)
            .submitted_from(&edit)
            .await;
        rejected.assert_redirect_back_with_errors(&["featured"]);
        app.halogen()
            .tenant(&forge)
            .edit::<PostResource>(post.id)
            .acting_as_staff(&editor)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .resource::<PostResource>()
            .assert_has_form_errors([Post::featured]);
    }
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::featured, false))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert!(!Post::find_or_fail(post.id).await?.featured);
    Ok(())
}

#[laravel::test]
async fn the_visibility_is_one_of_three_described_choices(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    let visibility = page.form_field("visibility");
    assert_eq!(visibility["component"], "Radio");
    assert_eq!(
        visibility["options"],
        json!([
            { "value": "public", "label": "Public" },
            { "value": "members", "label": "Members" },
            { "value": "private", "label": "Private" },
        ])
    );
    assert_eq!(
        visibility["descriptions"],
        json!({
            "public": "Anyone on the website.",
            "members": "Readers who are signed in.",
            "private": "Only the staff.",
        })
    );
    assert_eq!(visibility["inline"], true);
    assert_eq!(visibility["default"], "public");
    assert!(visibility.get("nullable").is_none());

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Open"))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Open")).await?.expect("created");
    assert_eq!(post.visibility, Visibility::Public);

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::visibility, Visibility::Members))
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .equals("record.visibility", "members");

    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    for invalid in [json!("secret"), json!(null), json!(["private"])] {
        let rejected = app
            .halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(post.id, json!({ "title": post.title, "visibility": invalid }))
            .acting_as_staff(&author)
            .submitted_from(&edit)
            .await;
        rejected.assert_redirect_back_with_errors(&["visibility"]);
        app.halogen()
            .tenant(&forge)
            .edit::<PostResource>(post.id)
            .acting_as_staff(&author)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .has("errors.visibility");
    }
    assert_eq!(Post::find_or_fail(post.id).await?.visibility, Visibility::Members);
    Ok(())
}

#[laravel::test]
async fn comments_are_switched_on_or_off_with_a_boolean_radio(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    let comments = page.form_field("comments_enabled");
    assert_eq!(comments["component"], "Radio");
    assert_eq!(comments["label"], "Comments");
    assert_eq!(comments["boolean"], true);
    assert_eq!(comments["default"], true);
    assert!(
        comments.get("options").is_none(),
        "the renderer labels `true` and `false` in the page's locale"
    );

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Open"))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "Open", "comments_enabled": true }))
        .await;
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Closed").set(Post::comments_enabled, false))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Closed")).await?.expect("created");
    assert!(!post.comments_enabled);

    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    for invalid in [json!("maybe"), json!("true"), json!(1), json!(null)] {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(post.id, json!({ "title": post.title, "comments_enabled": invalid }))
            .acting_as_staff(&author)
            .submitted_from(&edit)
            .await
            .assert_redirect_back_with_errors(&["comments_enabled"]);
    }
    assert!(!Post::find_or_fail(post.id).await?.comments_enabled);
    Ok(())
}

#[laravel::test]
async fn a_cover_is_uploaded_only_with_its_rights(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    let licensed = page.form_field("cover_licensed");
    assert_eq!(licensed["component"], "Checkbox");
    assert_eq!(licensed["accepted"], true);
    assert_eq!(licensed["visibleWhen"], json!({ "op": "filled", "field": "cover" }));
    page.assert_form_field_hidden("cover_licensed");

    // A post with a cover must hold its rights; one without has nothing to accept.
    let post = create!(Post::factory() { user: &author, title: "Covered", cover: "covers/a.jpg" })
        .recycle(&forge)
        .await?;
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .assert_form_field_visible("cover_licensed");
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::cover_licensed, false))
        .acting_as_staff(&author)
        .submitted_from(&edit)
        .await
        .assert_redirect_back_with_errors(&["cover_licensed"]);
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::cover_licensed, true))
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(&edit);
    assert!(Post::find_or_fail(post.id).await?.cover_licensed);

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Uncovered").set(Post::cover_licensed, false))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    Ok(())
}

#[laravel::test]
async fn the_seo_title_follows_the_title_and_the_canonical_url_is_set_on_import(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    assert_eq!(
        page.form_field("seo_title")["deriveFrom"],
        json!({ "field": "title", "using": "copy" })
    );
    let layouts = layouts(&page);
    let search = layouts
        .iter()
        .find(|component| component["heading"] == "Search engines")
        .expect("the Search engines section");
    assert_eq!(search["collapsed"], true);
    let fields: Vec<&Value> = search["children"]
        .as_array()
        .expect("the section's fields")
        .iter()
        .map(|field| &field["name"])
        .collect();
    assert_eq!(fields, ["seo_title", "canonical_url"]);

    // The browser derives the SEO title, and the server writes it as any field.
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "A long headline").set(Post::seo_title, "Short"))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "A long headline", "seo_title": "Short" }))
        .await;

    // Only the posts import sets the canonical URL: the form shows it, disabled, and never writes it.
    let imported = create!(Post::factory() { user: &author, title: "Imported", canonical_url: "https://old.test/a" })
        .recycle(&forge)
        .await?;
    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(imported.id)
        .acting_as_staff(&author)
        .await
        .assert_halogen();
    let canonical = edit.form_field("canonical_url");
    assert_eq!(
        (&canonical["hintHtml"], &canonical["hintColor"], &canonical["hintIcon"]),
        (&json!("Set on <strong>import</strong>"), &json!("info"), &json!("lock"))
    );
    assert_eq!(
        canonical["hintIconTooltip"],
        "An imported post points search engines at the address where it first ran."
    );
    edit.assert_form_field_disabled("canonical_url")
        .equals("record.canonical_url", "https://old.test/a");
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            imported.id,
            edit_of(&imported).set(Post::canonical_url, "not a url, and never checked"),
        )
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", imported.id));
    let imported = Post::find_or_fail(imported.id).await?;
    assert_eq!(imported.canonical_url.as_deref(), Some("https://old.test/a"));

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&author, "Fresh").set(Post::canonical_url, "https://evil.test"))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");
    let fresh = Post::first_where(Post::title.eq("Fresh")).await?.expect("created");
    assert_eq!(fresh.canonical_url, None);
    Ok(())
}

#[laravel::test]
async fn entries_show_the_record_on_the_edit_page_and_write_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    page.assert_infolist_entry_hidden("created_at")
        .assert_infolist_entry_hidden("word_count");
    assert_eq!(page.form_field("created_at")["label"], "Created");

    let post = create!(Post::factory() { user: &author, content: "<p>Three <em>short</em> words</p>" })
        .recycle(&forge)
        .await?;
    app.halogen()
        .tenant(&forge)
        .update_raw::<PostResource>(
            post.id,
            json!({ "title": post.title, "created_at": "2000-01-01T00:00:00Z" }),
        )
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.created_at, post.created_at);
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .has("record.created_at")
        .assert_infolist_entry_state("word_count", 3);
    Ok(())
}

#[laravel::test]
async fn sections_and_grids_lay_out_fields_that_validate_and_write(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    let page = create_page(&app, &editor).await;
    let layouts = layouts(&page);
    let layout = |component: &str, heading: Option<&str>| {
        layouts
            .iter()
            .find(|layout| {
                layout["component"] == component && heading.is_none_or(|heading| layout["heading"] == heading)
            })
            .unwrap_or_else(|| panic!("the post form has no {component}"))
    };

    // The content takes the room that the row leaves, beside an aside of the publishing settings.
    let row = layout("Flex", None);
    assert_eq!(row["from"], "3xl");
    assert_eq!(row["children"][0]["heading"], "Content");
    assert_eq!(row["children"][1]["grow"], false);
    assert_eq!(
        page.prop("resource.form.tableOfContents"),
        Some(&json!(true)),
        "the form lists its sections"
    );
    let children = |layout: &Value| -> Vec<String> {
        layout["children"]
            .as_array()
            .expect("a layout's children")
            .iter()
            .map(|child| child["name"].as_str().expect("a field").to_owned())
            .collect()
    };
    let section = layout("Section", Some("Publishing"));
    assert_eq!(section["heading"], "Publishing");
    assert_eq!(section["description"], "When and to whom readers see the post.");
    assert_eq!(section["collapsible"], true);
    assert!(section.get("collapsed").is_none() && section.get("name").is_none());
    assert_eq!(
        children(section),
        [
            "published",
            "published_at",
            "expires_on",
            "visibility",
            "comments_enabled",
            "featured"
        ]
    );
    let grid = layout("Grid", None);
    assert_eq!(grid["columns"], json!({ "default": 1, "md": 2 }));
    assert!(grid.get("columnSpan").is_none());
    assert_eq!(children(grid), ["stage", "tags"]);

    // The fields inside layouts are validated and written like the form's own.
    let at: Timestamp = "2026-12-02T10:30:00Z".parse().expect("a valid timestamp");
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(
            new_post(&editor, "Laid out")
                .set(Post::stage, Stage::InReview)
                .set(Post::published, true)
                .set(Post::published_at, at),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Laid out")).await?.expect("created");
    assert_eq!(
        (post.stage, post.published, post.published_at),
        (Stage::InReview, true, Some(at))
    );

    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);
    let invalid = [
        (json!({ "title": "Laid out", "stage": "archived" }), "stage"),
        (json!({ "title": "Laid out", "published": "on" }), "published"),
        (
            json!({ "title": "Laid out", "published": true, "published_at": "soon" }),
            "published_at",
        ),
    ];
    for (input, name) in invalid {
        let rejected = app
            .halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(post.id, input)
            .acting_as_staff(&editor)
            .submitted_from(&edit)
            .await;
        rejected.assert_redirect_back_with_errors(&[name]);
        app.halogen()
            .tenant(&forge)
            .edit::<PostResource>(post.id)
            .acting_as_staff(&editor)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .has(&format!("errors.{name}"));
    }
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!((post.stage, post.published), (Stage::InReview, true));
    Ok(())
}

#[laravel::test]
async fn publish_now_in_the_publishing_header_dates_the_post_for_its_save(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    let publishing = layouts(&page)
        .into_iter()
        .find(|layout| layout["heading"] == "Publishing")
        .expect("the Publishing section");
    assert_eq!(publishing["headerActions"][0]["name"], "publish-now");
    page.equals("formActions.publish-now", json!({}));

    let response = app
        .halogen()
        .tenant(&forge)
        .call_form_action::<PostResource, PublishNow>(new_post(&author, "Ready"))
        .acting_as_staff(&author)
        .await;
    response.assert_ok();
    let state = &response.patch().state;
    assert_eq!(state["published"], true);
    assert!(state["published_at"].is_string(), "dated now: {state:?}");
    app.assert_database_missing("posts", json!({ "title": "Ready" })).await;

    // An editor publishes a contributor's posts.
    app.halogen()
        .tenant(&forge)
        .call_form_action::<PostResource, PublishNow>(new_post(&contributor, "Mine"))
        .acting_as_staff(&contributor)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn an_articles_tables_sections_and_highlights_keep_only_what_the_editor_writes(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;

    let page = create_page(&app, &author).await;
    let content = page.form_field("content");
    let tools = content["toolbarButtons"].to_string();
    for tool in ["table", "details", "highlight", "grid"] {
        assert!(tools.contains(&format!("\"{tool}\"")), "{tool} in {tools}");
    }
    assert_eq!(content["floatingToolbars"]["table"][0], "tableAddColumnAfter");

    app.halogen().tenant(&forge)
        .store_raw::<PostResource>(json!({
            "user_id": author.id,
            "title": "Benchmarked",
            "content": concat!(
                r#"<table onmouseover="steal()" class="wide"><tbody><tr><th colspan="2" style="background: url(x)">Measure</th></tr>"#,
                r#"<tr><td data-secret="1">p50</td><td><mark data-color="red" style="background: red">18 ms</mark></td></tr></tbody></table>"#,
                r#"<details open ontoggle="steal()"><summary onclick="steal()">Why?</summary>"#,
                r#"<div data-type="detailsContent" data-x="1"><p>Speed.</p></div></details>"#,
                r#"<div data-type="grid" data-cols="99"><div data-type="gridColumn"><p>Pros</p></div></div>"#,
            ),
        }))
        .acting_as_staff(&author)
        .await
        .assert_redirect_contains("/edit");

    let post = Post::first_where(Post::title.eq("Benchmarked"))
        .await?
        .expect("created");
    assert_eq!(
        post.content.as_deref(),
        Some(concat!(
            r#"<table><tbody><tr><th colspan="2">Measure</th></tr><tr><td>p50</td><td><mark>18 ms</mark></td></tr></tbody></table>"#,
            r#"<details><summary>Why?</summary><div data-type="detailsContent"><p>Speed.</p></div></details>"#,
            r#"<div data-type="grid"><div data-type="gridColumn"><p>Pros</p></div></div>"#,
        )),
        "handlers, classes, styles, unknown data and a grid's columns past twelve are stripped"
    );
    Ok(())
}
