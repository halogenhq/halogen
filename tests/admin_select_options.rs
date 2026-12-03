//! The options of relationship selects (`modify_query`, `searchable_columns`, `option_label`,
//! `ignore_record` and `preload`), the select extras (option groups, disabled options, item limits and
//! `boolean`) and `enum_options` (T28.2).

use app::admin::resources::{CategoryResource, MeetupResource, PostResource};
use app::models::{Audience, Category, Meetup, Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::Value;

#[laravel::test]
async fn a_relationship_select_offers_what_its_query_finds_labelled_as_it_says(
    app: Application,
) -> laravel::Result<()> {
    let editor = create!(User::factory() { name: "Eve Editor", email: "eve@editor.test" }).await?;
    let unverified = create!(User::factory().unverified() { name: "Uma Unverified", email: "uma@editor.test" }).await?;

    // Only verified users review, labelled by name and email, and found by either.
    let options = |search: &str| {
        app.halogen()
            .search(search)
            .options::<PostResource>("reviewer_id")
            .acting_as(&editor)
    };
    let found = options("eve@").await.assert_ok().json();
    assert_eq!(
        found,
        json!([{ "value": editor.id.to_string(), "label": "Eve Editor (eve@editor.test)" }])
    );
    assert_eq!(options("Uma").await.assert_ok().json(), json!([]));

    // A write may only choose a reviewer that the select offers.
    let post = create!(Post::factory() { user: &editor, title: "Reviewed" }).await?;
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Reviewed")
                .set(Post::reviewer_id, unverified.id),
        )
        .acting_as(&editor)
        .await
        .assert_unprocessable()
        .assert_invalid(&["reviewer_id"]);
    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Reviewed")
                .set(Post::reviewer_id, editor.id),
        )
        .acting_as(&editor)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.reviewer_id, Some(editor.id));

    // The edit page labels the reviewer as the options do.
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals("optionLabels.reviewer_id", "Eve Editor (eve@editor.test)");
    Ok(())
}

#[laravel::test]
async fn a_category_cant_be_its_own_parent(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let news = create!(Category {
        name: "News",
        slug: "news"
    })
    .await?;
    let tech = create!(Category {
        name: "Tech",
        slug: "tech"
    })
    .await?;

    let create = app
        .halogen()
        .create::<CategoryResource>()
        .acting_as(&user)
        .await
        .assert_halogen();
    assert_eq!(
        create.form_field("parent_id")["relationship"],
        json!({ "titleAttribute": "name", "preload": true, "ignoreRecord": true })
    );

    // The edit page sends its record's route key, the slug, which the options leave out.
    let options = app
        .halogen()
        .query([("record", "news")])
        .options::<CategoryResource>("parent_id")
        .acting_as(&user)
        .await
        .assert_ok()
        .json();
    assert_eq!(options, json!([{ "value": tech.id.to_string(), "label": "Tech" }]));

    app.halogen()
        .update::<CategoryResource>(
            "news",
            FormData::new()
                .set(Category::name, "News")
                .set(Category::slug, "news")
                .set(Category::parent_id, news.id),
        )
        .acting_as(&user)
        .await
        .assert_unprocessable()
        .assert_invalid(&["parent_id"]);
    app.halogen()
        .update::<CategoryResource>(
            "news",
            FormData::new()
                .set(Category::name, "News")
                .set(Category::slug, "news")
                .set(Category::parent_id, tech.id),
        )
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/categories/news/edit");
    assert_eq!(Category::find_or_fail(news.id).await?.parent_id, Some(tech.id));
    Ok(())
}

#[laravel::test]
async fn the_meetup_form_groups_limits_and_labels_its_choices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let create = app
        .halogen()
        .create::<MeetupResource>()
        .acting_as(&user)
        .await
        .assert_halogen();
    let level = create.form_field("level");
    assert_eq!(level["options"], json!([{ "value": "open", "label": "Open to all" }]));
    assert_eq!(level["optionGroups"][1]["label"], "Deep dives");
    assert_eq!(level["disabledOptions"], json!(["masterclass"]));
    let languages = create.form_field("languages");
    assert_eq!((&languages["minItems"], &languages["maxItems"]), (&json!(1), &json!(3)));
    assert_eq!(create.form_field("paid")["boolean"], json!(true));
    assert_eq!(
        create.form_field("audiences")["options"][3],
        json!({ "value": "teams", "label": "Teams" })
    );

    let meetup = |choices: Value| {
        let mut input = json!({ "title": "Rust night", "starts_at": "18:30" });
        for (key, value) in choices.as_object().expect("an object") {
            input[key] = value.clone();
        }
        app.halogen().store_raw::<MeetupResource>(input).acting_as(&user)
    };
    for (invalid, field) in [
        (json!({ "level": "masterclass" }), "level"),
        (json!({ "level": "expert" }), "level"),
        (json!({ "languages": [] }), "languages"),
        (json!({ "languages": ["en", "vi", "fr", "de"] }), "languages"),
        (json!({ "paid": "maybe" }), "paid"),
        (json!({ "audiences": ["managers"] }), "audiences"),
    ] {
        meetup(invalid).await.assert_unprocessable().assert_invalid(&[field]);
    }
    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "Rust night")
                .set(Meetup::starts_at, civil::time(18, 30, 0, 0))
                .set(Meetup::level, "advanced")
                .set(Meetup::languages, vec!["en".to_owned(), "vi".to_owned()])
                .set(Meetup::paid, true)
                .set(Meetup::audiences, vec![Audience::Experts]),
        )
        .acting_as(&user)
        .await
        .assert_redirect_contains("/edit");
    let saved = Meetup::first_where(Meetup::title.eq("Rust night"))
        .await?
        .expect("created");
    assert_eq!(
        (saved.level.as_str(), saved.languages.0.as_slice(), saved.paid),
        ("advanced", ["en".to_owned(), "vi".to_owned()].as_slice(), true)
    );
    assert_eq!(saved.audiences.0, [Audience::Experts]);
    Ok(())
}
