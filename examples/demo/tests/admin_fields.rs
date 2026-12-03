use app::admin::resources::{CategoryResource, PostResource, UserResource};
use app::models::{Category, Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil};
use serde_json::Value;

#[laravel::test]
async fn text_inputs_hint_and_validate_their_variants(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let posts = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let title = posts.form_field("title");
    assert_eq!(title["component"], "TextInput");
    assert_eq!(title["required"], true);
    assert_eq!(title["maxLength"], 255);
    assert!(title.get("type").is_none());
    let users = app
        .halogen()
        .create::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    assert_eq!(users.form_field("email")["type"], "email");
    assert_eq!(users.form_field("password")["type"], "password");
    let categories = app
        .halogen()
        .create::<CategoryResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let slug = categories.form_field("slug");
    assert_eq!(slug["prefix"], "/categories/");
    assert!(slug.get("suffix").is_none());

    let too_long = app
        .halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, admin.id)
                .set(Post::title, "x".repeat(256)),
        )
        .acting_as(&admin)
        .submitted_from("/admin/posts/create")
        .await;
    too_long
        .assert_redirect_back_with_errors(&["title"])
        .assert_invalid_messages(&[("title", "255")]);
    app.halogen()
        .create::<PostResource>()
        .acting_as(&admin)
        .with_cookies_from(&too_long)
        .await
        .assert_halogen()
        .assert_has_form_errors(["title"]);
    app.halogen()
        .store::<UserResource>(
            FormData::new()
                .set(User::name, "Ann")
                .set(User::email, "not-an-email")
                .set(User::password, "secret123"),
        )
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, admin.id)
                .set(Post::title, "x".repeat(255)),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    assert!(Post::first_where(Post::title.eq("x".repeat(255))).await?.is_some());
    // The prefix is shown, not stored.
    app.halogen()
        .store::<CategoryResource>(
            FormData::new()
                .set(Category::name, "Guides")
                .set(Category::slug, "guides"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("categories", json!({ "slug": "guides" })).await;
    Ok(())
}

#[laravel::test]
async fn textarea_writes_a_nullable_text_column(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let body = create.form_field("body");
    assert_eq!(body["component"], "Textarea");
    assert_eq!(body["nullable"], true);
    assert_eq!(body["maxLength"], 5_000);
    assert_eq!(body["columnSpan"], json!({ "default": "full" }));
    assert_eq!(body["rows"], 6);
    assert_eq!(body["autosize"], true);

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Lines")
                .set(Post::body, "First line\nSecond line"),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Lines"))
        .await?
        .expect("the post was created");
    assert_eq!(post.body.as_deref(), Some("First line\nSecond line"));

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Too long")
                .set(Post::body, "x".repeat(5_001)),
        )
        .acting_as(&author)
        .submitted_from("/admin/posts/create")
        .await
        .assert_redirect_back_with_errors(&["body"]);
    app.assert_database_missing("posts", json!({ "title": "Too long" }))
        .await;

    let post = create!(Post::factory() { user: &author, title: "Cleared", body: "Gone soon" }).await?;
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Cleared")
                .set(Post::body, None),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.body, None);
    Ok(())
}

#[laravel::test]
async fn selects_write_one_of_their_options(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let status = create.form_field("status");
    assert_eq!(status["component"], "Select");
    assert_eq!(
        status["options"],
        json!([
            { "value": "draft", "label": "Draft" },
            { "value": "review", "label": "In review" },
            { "value": "published", "label": "Published" },
        ])
    );
    assert_eq!(status["default"], "draft");
    assert!(status.get("multiple").is_none() && status.get("nullable").is_none());

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Defaults"),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Defaults")).await?.expect("created");
    assert_eq!(post.status, "draft");

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Reviewed")
                .set(Post::status, "review"),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Reviewed")).await?.expect("created");
    assert_eq!(post.status, "review");

    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.status", "review");
    let edit = app.halogen().edit_url::<PostResource>(post.id);
    let invalid = [
        (json!({ "status": "archived" }), "status"),
        (json!({ "status": null }), "status"),
        (json!({ "status": ["review"] }), "status"),
    ];
    for (mut input, name) in invalid {
        input["title"] = json!("Reviewed");
        let rejected = app
            .halogen()
            .update_raw::<PostResource>(post.id, input)
            .acting_as(&author)
            .submitted_from(&edit)
            .await;
        rejected.assert_redirect_back_with_errors(&[name]);
        app.halogen()
            .edit::<PostResource>(post.id)
            .acting_as(&author)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .has(&format!("errors.{name}"));
    }
    assert_eq!(Post::find_or_fail(post.id).await?.status, "review");
    Ok(())
}

#[laravel::test]
async fn toggles_write_booleans_and_reject_anything_else(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let published = create.form_field("published");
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
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Switched on")
                .set(Post::published, true),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "Switched on", "published": true }))
        .await;

    let post = create!(Post::factory().published() { user: &author }).await?;
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.published", true);
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, &post.title)
                .set(Post::published, false),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert!(!Post::find_or_fail(post.id).await?.published);

    for invalid in [json!("on"), json!(1), json!(null)] {
        app.halogen()
            .store_raw::<PostResource>(json!({ "user_id": author.id, "title": "Not a boolean", "published": invalid }))
            .acting_as(&author)
            .submitted_from("/admin/posts/create")
            .await
            .assert_redirect_back_with_errors(&["published"]);
    }
    app.assert_database_missing("posts", json!({ "title": "Not a boolean" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn date_time_pickers_read_and_write_iso_strings(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let picker = create.form_field("published_at");
    assert_eq!(picker["component"], "DateTimePicker");
    assert_eq!(picker["label"], "Published at");
    assert_eq!(picker["required"], false);
    assert!(picker.get("withoutTime").is_none());

    app.halogen()
        .store_raw::<PostResource>(
            json!({ "user_id": author.id, "title": "Scheduled", "published": true, "published_at": "2026-12-02T17:30:00+07:00" }),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Scheduled"))
        .await?
        .expect("the post was created");
    let at: Timestamp = "2026-12-02T10:30:00Z".parse().expect("a valid timestamp");
    assert_eq!(post.published_at, Some(at), "the offset is kept as the same instant");

    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.published_at", "2026-12-02T10:30:00Z");

    let reschedule = |published_at: &str| {
        app.halogen()
            .update_raw::<PostResource>(
                post.id,
                json!({ "user_id": author.id, "title": "Scheduled", "published": true, "published_at": published_at }),
            )
            .acting_as(&author)
    };
    for local in ["2026-12-02T10:30", "2026-12-02 10:30:00", "tomorrow"] {
        reschedule(local)
            .await
            .assert_unprocessable()
            .assert_invalid(&["published_at"]);
    }
    reschedule("2026-12-02T10:30")
        .submitted_from(&app.halogen().edit_url::<PostResource>(post.id))
        .await
        .assert_redirect_back_with_errors(&["published_at"]);
    assert_eq!(Post::find_or_fail(post.id).await?.published_at, Some(at));

    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Scheduled")
                .set(Post::published, true)
                .set(Post::published_at, None),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(
        Post::find_or_fail(post.id).await?.published_at,
        None,
        "null clears the column"
    );
    Ok(())
}

#[laravel::test]
async fn date_pickers_write_calendar_dates(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let expires = create.form_field("expires_on");
    assert_eq!(expires["component"], "DateTimePicker");
    assert_eq!(expires["withoutTime"], true);
    assert_eq!(expires["helperText"], "The last day the post is shown.");

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Expiring")
                .set(Post::expires_on, civil::date(2026, 12, 31)),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Expiring")).await?.expect("created");
    assert_eq!(post.expires_on, Some(civil::date(2026, 12, 31)));
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.expires_on", "2026-12-31");

    let edit = app.halogen().edit_url::<PostResource>(post.id);
    for invalid in ["2026-12-31T00:00:00Z", "31/12/2026", "2026-02-30"] {
        app.halogen()
            .update_raw::<PostResource>(post.id, json!({ "title": "Expiring", "expires_on": invalid }))
            .acting_as(&author)
            .submitted_from(&edit)
            .await
            .assert_redirect_back_with_errors(&["expires_on"]);
    }
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Expiring").set(Post::expires_on, None),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.expires_on, None);
    Ok(())
}

#[laravel::test]
async fn relationship_selects_search_the_related_records(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { name: "Zoe Admin", email: "zoe@example.com" }).await?;
    create!(User::factory() { name: "Ann Writer", email: "ann@example.com" }).await?;
    let bob = create!(User::factory() { name: "Bob Editor", email: "bob@example.com" }).await?;
    let guest = create!(User::factory() { name: "Gus Guest", email: "gus@guest.test" }).await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let author = create.form_field("user_id");
    assert_eq!(author["relationship"], json!({ "titleAttribute": "name" }));
    assert!(author.get("options").is_none(), "the options come from the endpoint");

    let all = app.halogen().options::<PostResource>("user_id").acting_as(&admin).await;
    all.assert_ok();
    let names: Vec<Value> = all
        .json()
        .as_array()
        .expect("a list of options")
        .iter()
        .map(|option| option["label"].clone())
        .collect();
    assert_eq!(
        names,
        ["Ann Writer", "Bob Editor", "Gus Guest", "Zoe Admin"],
        "ordered by title"
    );

    let found = app
        .halogen()
        .search("edit")
        .options::<PostResource>("user_id")
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(found, json!([{ "value": bob.id.to_string(), "label": "Bob Editor" }]));
    let none = app
        .halogen()
        .search("nobody")
        .options::<PostResource>("user_id")
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(none, json!([]));

    // Only relationship selects have options, and only for users who may see the related records.
    for field in ["title", "status"] {
        app.halogen()
            .options::<PostResource>(field)
            .acting_as(&admin)
            .await
            .assert_not_found();
    }
    app.get("/admin/nothing/fields/user_id/options")
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.halogen()
        .options::<PostResource>("user_id")
        .acting_as(&guest)
        .await
        .assert_forbidden();
    app.halogen()
        .options::<CategoryResource>("parent_id")
        .acting_as(&guest)
        .await
        .assert_ok();

    // The edit page names the chosen record before any search.
    let news = Category::create().name("News").slug("news").await?;
    let releases = Category::create()
        .name("Releases")
        .slug("releases")
        .parent_id(news.id)
        .await?;
    app.halogen()
        .edit::<CategoryResource>("releases")
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("optionLabels", json!({ "parent_id": "News" }));
    app.halogen()
        .edit::<CategoryResource>("news")
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("optionLabels", json!({}));
    let post = create!(Post::factory() { user: &admin }).await?;
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("optionLabels", json!({}));
    let parents = app
        .halogen()
        .search("new")
        .options::<CategoryResource>("parent_id")
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(parents, json!([{ "value": news.id.to_string(), "label": "News" }]));
    assert_eq!(releases.parent_id, Some(news.id));
    Ok(())
}

#[laravel::test]
async fn text_inputs_on_number_columns_write_numbers_within_their_bounds(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let reading_time = create.form_field("reading_time");
    assert_eq!(
        (&reading_time["component"], &reading_time["type"]),
        (&json!("TextInput"), &json!("number"))
    );
    assert_eq!(
        (&reading_time["minValue"], &reading_time["maxValue"]),
        (&json!(1), &json!(600))
    );
    assert_eq!(
        (&reading_time["inputMode"], &reading_time["nullable"]),
        (&json!("numeric"), &json!(true))
    );

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Timed")
                .set(Post::reading_time, 12),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Timed")).await?.expect("created");
    assert_eq!(post.reading_time, Some(12));
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.reading_time", 12);

    let edit = app.halogen().edit_url::<PostResource>(post.id);
    for invalid in [json!(0), json!(601), json!(2.5), json!("soon")] {
        app.halogen()
            .update_raw::<PostResource>(post.id, json!({ "title": "Timed", "reading_time": invalid }))
            .acting_as(&author)
            .submitted_from(&edit)
            .await
            .assert_redirect_back_with_errors(&["reading_time"]);
    }
    assert_eq!(Post::find_or_fail(post.id).await?.reading_time, Some(12));

    app.halogen()
        .update_raw::<PostResource>(post.id, json!({ "title": "Timed", "reading_time": "45" }))
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.reading_time, Some(45));
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Timed").set(Post::reading_time, None),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.reading_time, None);
    Ok(())
}

#[laravel::test]
async fn checkboxes_write_booleans_and_reject_anything_else(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let featured = create.form_field("featured");
    assert_eq!(featured["component"], "Checkbox");
    assert_eq!(featured["label"], "Featured");
    assert_eq!(featured["required"], false);
    assert_eq!(featured["default"], false);
    assert_eq!(featured["helperText"], "Pin the post to the top of the home page.");
    assert!(featured.get("accepted").is_none());

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Unchecked"),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "Unchecked", "featured": false }))
        .await;
    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Checked")
                .set(Post::featured, true),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Checked")).await?.expect("created");
    assert!(post.featured);

    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.featured", true);
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Checked").set(Post::featured, false),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert!(!Post::find_or_fail(post.id).await?.featured);

    let edit = app.halogen().edit_url::<PostResource>(post.id);
    for invalid in [json!("on"), json!(1), json!(null)] {
        let rejected = app
            .halogen()
            .update_raw::<PostResource>(post.id, json!({ "title": "Checked", "featured": invalid }))
            .acting_as(&author)
            .submitted_from(&edit)
            .await;
        rejected.assert_redirect_back_with_errors(&["featured"]);
        app.halogen()
            .edit::<PostResource>(post.id)
            .acting_as(&author)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .assert_has_form_errors(["featured"]);
    }
    assert!(!Post::find_or_fail(post.id).await?.featured);
    Ok(())
}

#[laravel::test]
async fn radios_write_one_of_their_options(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let visibility = create.form_field("visibility");
    assert_eq!(visibility["component"], "Radio");
    assert_eq!(
        visibility["options"],
        json!([
            { "value": "public", "label": "Public" },
            { "value": "members", "label": "Members only" },
            { "value": "private", "label": "Private" },
        ])
    );
    assert_eq!(visibility["inline"], true);
    assert_eq!(visibility["default"], "public");
    assert!(visibility.get("nullable").is_none());

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::user_id, author.id).set(Post::title, "Open"))
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Open")).await?.expect("created");
    assert_eq!(post.visibility, "public");

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Members")
                .set(Post::visibility, "members"),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Members")).await?.expect("created");
    assert_eq!(post.visibility, "members");
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.visibility", "members");

    let edit = app.halogen().edit_url::<PostResource>(post.id);
    for invalid in [json!("secret"), json!(null), json!(["private"])] {
        let rejected = app
            .halogen()
            .update_raw::<PostResource>(post.id, json!({ "title": "Members", "visibility": invalid }))
            .acting_as(&author)
            .submitted_from(&edit)
            .await;
        rejected.assert_redirect_back_with_errors(&["visibility"]);
        app.halogen()
            .edit::<PostResource>(post.id)
            .acting_as(&author)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .has("errors.visibility");
    }
    assert_eq!(Post::find_or_fail(post.id).await?.visibility, "members");

    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Members")
                .set(Post::visibility, "private"),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.visibility, "private");
    Ok(())
}

#[laravel::test]
async fn date_pickers_write_dates_within_their_bounds(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let starts = create.form_field("starts_on");
    assert_eq!(starts["component"], "DateTimePicker");
    assert_eq!(starts["withoutTime"], true);
    assert_eq!(starts["minDate"], "2020-01-01");
    assert_eq!(starts["required"], false);

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Starting")
                .set(Post::starts_on, civil::date(2026, 12, 2)),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Starting")).await?.expect("created");
    assert_eq!(post.starts_on, Some(civil::date(2026, 12, 2)));
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.starts_on", "2026-12-02");

    let edit = app.halogen().edit_url::<PostResource>(post.id);
    let invalid = [
        ("2019-12-31", "after or equal to 2020-01-01"),
        ("2026-02-30", "valid date"),
        ("2026-12-02T00:00:00Z", "valid date"),
    ];
    for (starts_on, message) in invalid {
        app.halogen()
            .update_raw::<PostResource>(post.id, json!({ "title": "Starting", "starts_on": starts_on }))
            .acting_as(&author)
            .submitted_from(&edit)
            .await
            .assert_redirect_back_with_errors(&["starts_on"])
            .assert_invalid_messages(&[("starts_on", message)]);
    }
    assert_eq!(
        Post::find_or_fail(post.id).await?.starts_on,
        Some(civil::date(2026, 12, 2))
    );

    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new().set(Post::title, "Starting").set(Post::starts_on, None),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.starts_on, None);
    Ok(())
}

#[laravel::test]
async fn passwords_are_masked_and_hashed_on_save(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let users = app
        .halogen()
        .create::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let password = users.form_field("password");
    assert_eq!(
        (&password["component"], &password["type"]),
        (&json!("TextInput"), &json!("password"))
    );
    assert_eq!(password["revealable"], true);
    assert_eq!(password["requiredOn"], json!(["create"]));
    assert_eq!(password["minLength"], 8);
    assert!(password.get("hiddenOn").is_none());

    for invalid in ["", "short"] {
        app.halogen()
            .store::<UserResource>(
                FormData::new()
                    .set(User::name, "Pat")
                    .set(User::email, "pat@example.com")
                    .set(User::password, invalid),
            )
            .acting_as(&admin)
            .await
            .assert_unprocessable()
            .assert_invalid(&["password"]);
    }
    app.halogen()
        .store::<UserResource>(
            FormData::new()
                .set(User::name, "Pat")
                .set(User::email, "pat@example.com")
                .set(User::password, "correct horse"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_missing(
        "users",
        json!({ "email": "pat@example.com", "password": "correct horse" }),
    )
    .await;
    let pat = User::first_where(User::email.eq("pat@example.com"))
        .await?
        .expect("the user was created");
    assert!(laravel::hash::check("correct horse", pat.password.as_ref()).await);

    app.halogen()
        .edit::<UserResource>(pat.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_form_field_exists("password")
        .missing("record.password");
    app.halogen()
        .update::<UserResource>(
            pat.id,
            FormData::new()
                .set(User::name, "Pat")
                .set(User::email, "pat@example.com")
                .set(User::password, "battery staple"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/users/{}/edit", pat.id));
    let pat = User::find_or_fail(pat.id).await?;
    assert!(laravel::hash::check("battery staple", pat.password.as_ref()).await);
    Ok(())
}

#[laravel::test]
async fn hidden_fields_write_their_value_and_text_entries_show_the_record(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let source = create.form_field("source");
    assert_eq!(source["component"], "Hidden");
    assert_eq!(source["default"], "panel");
    let created = create.form_field("created_at");
    assert_eq!(created["component"], "TextEntry");
    assert_eq!(created["label"], "Created");
    assert_eq!(created["hiddenOn"], json!(["create"]));

    // A create that leaves the hidden field out writes its default.
    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "From the panel"),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("From the panel"))
        .await?
        .expect("the post was created");
    assert_eq!(post.source, "panel");
    let imported = create!(Post::factory() { user: &author, title: "Imported" }).await?;
    assert_eq!(imported.source, "import");

    // The edit page sends the record's value back, which keeps it.
    app.halogen()
        .update::<PostResource>(
            imported.id,
            FormData::new()
                .set(Post::title, "Imported, edited")
                .set(Post::source, "import"),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", imported.id));
    assert_eq!(Post::find_or_fail(imported.id).await?.source, "import");

    // An entry writes nothing, even when it shows a column.
    app.halogen()
        .update_raw::<PostResource>(
            post.id,
            json!({ "title": "From the panel", "created_at": "2000-01-01T00:00:00Z" }),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.created_at, post.created_at);
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.source", "panel")
        .has("record.created_at");

    // A state entry shows what it computes from the record.
    let counted = create!(Post::factory() { user: &author, body: "Three short words" }).await?;
    app.halogen()
        .edit::<PostResource>(counted.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.word_count", 3);
    Ok(())
}

#[laravel::test]
async fn sections_and_grids_lay_out_fields_that_validate_and_write(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let components = create
        .prop("resource.form.components")
        .and_then(Value::as_array)
        .expect("the form's components");
    let layout = |component: &str| {
        components
            .iter()
            .find(|layout| layout["component"] == component)
            .unwrap_or_else(|| panic!("the post form has no {component}"))
    };
    let children = |layout: &Value| -> Vec<String> {
        layout["children"]
            .as_array()
            .expect("a layout's children")
            .iter()
            .map(|child| child["name"].as_str().expect("a field").to_owned())
            .collect()
    };
    let section = layout("Section");
    assert_eq!(section["heading"], "Publishing");
    assert_eq!(section["description"], "When readers see the post.");
    assert_eq!(section["collapsible"], true);
    assert!(section.get("collapsed").is_none() && section.get("name").is_none());
    assert_eq!(children(section), ["published", "published_at"]);
    let grid = layout("Grid");
    assert_eq!(grid["columns"], json!({ "md": 2 }));
    assert!(grid.get("columnSpan").is_none());
    assert_eq!(children(grid), ["status", "tags"]);
    assert_eq!(create.form_field("published")["component"], "Toggle");

    // The fields inside layouts are validated and written like the form's own.
    let at: Timestamp = "2026-12-02T10:30:00Z".parse().expect("a valid timestamp");
    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Laid out")
                .set(Post::status, "review")
                .set(Post::published, true)
                .set(Post::published_at, at),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Laid out")).await?.expect("created");
    assert_eq!(post.status, "review");
    assert!(post.published);
    assert_eq!(post.published_at, Some(at));

    let edit = app.halogen().edit_url::<PostResource>(post.id);
    let invalid = [
        (json!({ "status": "archived" }), "status"),
        (json!({ "published": "on" }), "published"),
        (json!({ "published": true, "published_at": "soon" }), "published_at"),
    ];
    for (mut input, name) in invalid {
        input["title"] = json!("Laid out");
        let rejected = app
            .halogen()
            .update_raw::<PostResource>(post.id, input)
            .acting_as(&author)
            .submitted_from(&edit)
            .await;
        rejected.assert_redirect_back_with_errors(&[name]);
        app.halogen()
            .edit::<PostResource>(post.id)
            .acting_as(&author)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .has(&format!("errors.{name}"));
    }
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!((post.status.as_str(), post.published), ("review", true));
    Ok(())
}

#[laravel::test]
async fn radios_describe_their_options_and_write_booleans(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    assert_eq!(
        create.form_field("visibility")["descriptions"],
        json!({ "members": "Readers who are signed in.", "private": "Only you." })
    );
    let comments = create.form_field("comments_enabled");
    assert_eq!(comments["component"], "Radio");
    assert_eq!(comments["label"], "Comments");
    assert_eq!(comments["boolean"], true);
    assert_eq!(comments["default"], true);
    assert!(
        comments.get("options").is_none(),
        "the renderer labels `true` and `false` in the page's locale"
    );

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::user_id, author.id).set(Post::title, "Open"))
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "Open", "comments_enabled": true }))
        .await;
    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Closed")
                .set(Post::comments_enabled, false),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Closed")).await?.expect("created");
    assert!(!post.comments_enabled);
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.comments_enabled", false);

    let edit = app.halogen().edit_url::<PostResource>(post.id);
    for invalid in [json!("maybe"), json!("true"), json!(1), json!(null)] {
        app.halogen()
            .update_raw::<PostResource>(post.id, json!({ "title": "Closed", "comments_enabled": invalid }))
            .acting_as(&author)
            .submitted_from(&edit)
            .await
            .assert_redirect_back_with_errors(&["comments_enabled"]);
    }
    assert!(!Post::find_or_fail(post.id).await?.comments_enabled);

    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Closed")
                .set(Post::comments_enabled, true),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert!(Post::find_or_fail(post.id).await?.comments_enabled);
    Ok(())
}

#[laravel::test]
async fn declined_checkboxes_must_be_left_unchecked(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let sponsored = create.form_field("sponsored");
    assert_eq!(sponsored["component"], "Checkbox");
    assert_eq!(sponsored["default"], false);
    assert_eq!(sponsored["hiddenOn"], json!(["edit"]));
    assert!(sponsored.get("accepted").is_none());

    let create_url = app.halogen().create_url::<PostResource>();
    let rejected = app
        .halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Sponsored")
                .set(Post::sponsored, true),
        )
        .acting_as(&author)
        .submitted_from(&create_url)
        .await;
    rejected
        .assert_redirect_back_with_errors(&["sponsored"])
        .assert_invalid_messages(&[("sponsored", "must be declined")]);
    app.assert_database_missing("posts", json!({ "title": "Sponsored" }))
        .await;

    for (title, sponsored) in [("Unsponsored", Some(false)), ("Left out", None)] {
        let mut post = FormData::new().set(Post::user_id, author.id).set(Post::title, title);
        if let Some(sponsored) = sponsored {
            post = post.set(Post::sponsored, sponsored);
        }
        app.halogen()
            .store::<PostResource>(post)
            .acting_as(&author)
            .await
            .assert_redirect_contains("/edit");
        app.assert_database_has("posts", json!({ "title": title, "sponsored": false }))
            .await;
    }
    Ok(())
}
