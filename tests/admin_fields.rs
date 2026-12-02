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
        .store::<PostResource>(json!({ "user_id": admin.id.to_string(), "title": "x".repeat(256) }))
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
        .has("errors.title");
    app.halogen()
        .store::<UserResource>(json!({ "name": "Ann", "email": "not-an-email", "password": "secret123" }))
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    app.halogen()
        .store::<PostResource>(json!({ "user_id": admin.id.to_string(), "title": "x".repeat(255) }))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/posts");
    assert!(Post::first_where(Post::title.eq("x".repeat(255))).await?.is_some());
    // The prefix is shown, not stored.
    app.halogen()
        .store::<CategoryResource>(json!({ "name": "Guides", "slug": "guides" }))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/categories");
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
    assert_eq!(body["columnSpan"], "full");
    assert_eq!(body["rows"], 6);
    assert_eq!(body["autosize"], true);

    app.halogen()
        .store::<PostResource>(json!({ "user_id": author.id, "title": "Lines", "body": "First line\nSecond line" }))
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::first_where(Post::title.eq("Lines"))
        .await?
        .expect("the post was created");
    assert_eq!(post.body.as_deref(), Some("First line\nSecond line"));

    app.halogen()
        .store::<PostResource>(json!({ "user_id": author.id, "title": "Too long", "body": "x".repeat(5_001) }))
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
            json!({ "user_id": author.id, "title": "Cleared", "body": null }),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    assert_eq!(Post::find_or_fail(post.id).await?.body, None);
    Ok(())
}

#[laravel::test]
async fn selects_write_one_of_their_options_or_several(app: Application) -> laravel::Result<()> {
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
    let tags = create.form_field("tags");
    assert_eq!(tags["options"][0], json!({ "value": "rust", "label": "Rust" }));
    assert_eq!((&tags["multiple"], &tags["searchable"]), (&json!(true), &json!(true)));
    assert_eq!(tags["default"], json!([]));

    app.halogen()
        .store::<PostResource>(json!({ "user_id": author.id, "title": "Defaults" }))
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::first_where(Post::title.eq("Defaults")).await?.expect("created");
    assert_eq!((post.status.as_str(), post.tags.0.len()), ("draft", 0));

    app.halogen()
        .store::<PostResource>(
            json!({ "user_id": author.id, "title": "Tagged", "status": "review", "tags": ["rust", "react"] }),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::first_where(Post::title.eq("Tagged")).await?.expect("created");
    assert_eq!(post.status, "review");
    assert_eq!(post.tags.0, ["rust", "react"]);

    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.status", "review")
        .equals("record.tags", json!(["rust", "react"]));
    let edit = app.halogen().edit_url::<PostResource>(post.id);
    let invalid = [
        (json!({ "status": "archived" }), "status"),
        (json!({ "status": null }), "status"),
        (json!({ "tags": ["rust", "java"] }), "tags"),
        (json!({ "tags": "rust" }), "tags"),
    ];
    for (mut input, name) in invalid {
        input["title"] = json!("Tagged");
        let rejected = app
            .halogen()
            .update::<PostResource>(post.id, input)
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
    assert_eq!((post.status.as_str(), post.tags.0.len()), ("review", 2));

    app.halogen()
        .update::<PostResource>(post.id, json!({ "title": "Tagged", "tags": [] }))
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    assert!(
        Post::find_or_fail(post.id).await?.tags.0.is_empty(),
        "a cleared select writes []"
    );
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
    assert_eq!(published["onLabel"], "Visible on the site");
    assert_eq!(published["offLabel"], "Hidden");

    app.halogen()
        .store::<PostResource>(json!({ "user_id": author.id.to_string(), "title": "Switched on", "published": true }))
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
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
            json!({ "user_id": author.id, "title": post.title, "published": false }),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    assert!(!Post::find_or_fail(post.id).await?.published);

    for invalid in [json!("on"), json!(1), json!(null)] {
        app.halogen()
            .store::<PostResource>(json!({ "user_id": author.id, "title": "Not a boolean", "published": invalid }))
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
        .store::<PostResource>(
            json!({ "user_id": author.id, "title": "Scheduled", "published_at": "2026-12-02T17:30:00+07:00" }),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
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
            .update::<PostResource>(
                post.id,
                json!({ "user_id": author.id, "title": "Scheduled", "published_at": published_at }),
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
            json!({ "user_id": author.id, "title": "Scheduled", "published_at": null }),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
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
        .store::<PostResource>(json!({ "user_id": author.id, "title": "Expiring", "expires_on": "2026-12-31" }))
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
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
            .update::<PostResource>(post.id, json!({ "title": "Expiring", "expires_on": invalid }))
            .acting_as(&author)
            .submitted_from(&edit)
            .await
            .assert_redirect_back_with_errors(&["expires_on"]);
    }
    app.halogen()
        .update::<PostResource>(post.id, json!({ "title": "Expiring", "expires_on": null }))
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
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
        .query([("search", "edit")])
        .options::<PostResource>("user_id")
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(found, json!([{ "value": bob.id.to_string(), "label": "Bob Editor" }]));
    let none = app
        .halogen()
        .query([("search", "nobody")])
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
        .query([("search", "new")])
        .options::<CategoryResource>("parent_id")
        .acting_as(&admin)
        .await
        .json();
    assert_eq!(parents, json!([{ "value": news.id.to_string(), "label": "News" }]));
    assert_eq!(releases.parent_id, Some(news.id));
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
    assert_eq!(grid["columns"], 2);
    assert!(grid.get("columnSpan").is_none());
    assert_eq!(children(grid), ["status", "tags"]);
    assert_eq!(create.form_field("published")["component"], "Toggle");

    // The fields inside layouts are validated and written like the form's own.
    app.halogen()
        .store::<PostResource>(json!({
            "user_id": author.id,
            "title": "Laid out",
            "status": "review",
            "tags": ["rust"],
            "published": true,
            "published_at": "2026-12-02T10:30:00Z",
        }))
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    let post = Post::first_where(Post::title.eq("Laid out")).await?.expect("created");
    assert_eq!(
        (post.status.as_str(), post.tags.0.clone()),
        ("review", vec!["rust".to_owned()])
    );
    assert!(post.published);
    let at: Timestamp = "2026-12-02T10:30:00Z".parse().expect("a valid timestamp");
    assert_eq!(post.published_at, Some(at));

    let edit = app.halogen().edit_url::<PostResource>(post.id);
    let invalid = [
        (json!({ "status": "archived" }), "status"),
        (json!({ "published": "on" }), "published"),
        (json!({ "published_at": "soon" }), "published_at"),
    ];
    for (mut input, name) in invalid {
        input["title"] = json!("Laid out");
        let rejected = app
            .halogen()
            .update::<PostResource>(post.id, input)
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
