//! A select whose options depend on another field's value (P7 T7.3): the post's subcategory is one
//! of its category's children.

use app::admin::resources::PostResource;
use app::models::{Category, Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

struct Categories {
    news: Category,
    releases: Category,
    interviews: Category,
    tech: Category,
    rust: Category,
}

async fn categories() -> laravel::Result<Categories> {
    let news = Category::create().name("News").slug("news").await?;
    let tech = Category::create().name("Tech").slug("tech").await?;
    let child = |name: &'static str, parent: i64| {
        Category::create()
            .name(name)
            .slug(name.to_lowercase())
            .parent_id(parent)
    };
    Ok(Categories {
        releases: child("Releases", news.id).await?,
        interviews: child("Interviews", news.id).await?,
        rust: child("Rust", tech.id).await?,
        news,
        tech,
    })
}

fn option(category: &Category) -> Value {
    json!({ "value": category.id.to_string(), "label": category.name })
}

#[laravel::test]
async fn the_options_are_the_parents_children(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let Categories {
        news,
        releases,
        interviews,
        tech,
        rust,
    } = categories().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let subcategory = create.form_field("subcategory_id");
    assert_eq!(subcategory["optionsFrom"], "category_id");
    assert!(
        subcategory.get("options").is_none(),
        "the options come from the endpoint"
    );

    let options = |parent: Option<String>| {
        let panel = app.halogen();
        let panel = match parent {
            Some(parent) => panel.query([("parent", parent)]),
            None => panel,
        };
        panel.options::<PostResource>("subcategory_id").acting_as(&author)
    };
    assert_eq!(
        options(Some(news.id.to_string())).await.json(),
        json!([option(&interviews), option(&releases)]),
        "ordered by name"
    );
    assert_eq!(options(Some(tech.id.to_string())).await.json(), json!([option(&rust)]));
    assert_eq!(options(Some(rust.id.to_string())).await.json(), json!([]));
    assert_eq!(options(None).await.json(), json!([]));
    assert_eq!(options(Some("nothing".into())).await.json(), json!([]));

    // A field whose options neither depend on another field nor come from a relationship has none.
    app.halogen()
        .query([("parent", news.id)])
        .options::<PostResource>("title")
        .acting_as(&author)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_create_chooses_among_the_options_of_the_parent_it_writes(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let Categories {
        news, releases, rust, ..
    } = categories().await?;
    let store = |title: &str, category: Option<i64>, subcategory: Option<i64>| {
        app.halogen()
            .store::<PostResource>(
                FormData::new()
                    .set(Post::user_id, author.id)
                    .set(Post::title, title)
                    .set(Post::category_id, category)
                    .set(Post::subcategory_id, subcategory),
            )
            .acting_as(&author)
    };

    store("Elsewhere", Some(news.id), Some(rust.id))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("subcategory_id", "The selected subcategory is invalid.")]);
    store("Orphan", None, Some(releases.id))
        .await
        .assert_unprocessable()
        .assert_invalid(&["subcategory_id"]);
    app.assert_database_missing("posts", json!({ "title": "Elsewhere" }))
        .await;
    app.assert_database_missing("posts", json!({ "title": "Orphan" })).await;

    store("Released", Some(news.id), Some(releases.id))
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has(
        "posts",
        json!({ "title": "Released", "category_id": news.id, "subcategory_id": releases.id }),
    )
    .await;
    store("Unsorted", Some(news.id), None)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has(
        "posts",
        json!({ "title": "Unsorted", "category_id": news.id, "subcategory_id": null }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn an_update_checks_the_choice_against_the_parent(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let Categories {
        news,
        releases,
        tech,
        rust,
        ..
    } = categories().await?;
    let post = create!(Post::factory() {
        user: &author,
        category_id: news.id,
        subcategory_id: releases.id,
    })
    .await?;
    let update = |category: Option<i64>, subcategory: i64| {
        let mut input = FormData::new()
            .set(Post::title, "Filed")
            .set(Post::subcategory_id, subcategory);
        if let Some(category) = category {
            input = input.set(Post::category_id, category);
        }
        app.halogen().update::<PostResource>(post.id, input).acting_as(&author)
    };
    let edited = format!("/admin/posts/{}/edit", post.id);

    // A new category doesn't offer the subcategory of the old one.
    update(Some(tech.id), releases.id)
        .await
        .assert_unprocessable()
        .assert_invalid(&["subcategory_id"]);
    // An input that leaves the category out is checked against the post's.
    update(None, rust.id)
        .await
        .assert_unprocessable()
        .assert_invalid(&["subcategory_id"]);
    app.assert_database_has(
        "posts",
        json!({ "id": post.id, "category_id": news.id, "subcategory_id": releases.id }),
    )
    .await;

    update(Some(tech.id), rust.id).await.assert_redirect_to(&edited);
    app.assert_database_has(
        "posts",
        json!({ "id": post.id, "category_id": tech.id, "subcategory_id": rust.id }),
    )
    .await;

    // A subcategory moved to another category since stays on a save that keeps both.
    Category::find_or_fail(rust.id)
        .await?
        .update()
        .parent_id(news.id)
        .await?;
    update(Some(tech.id), rust.id).await.assert_redirect_to(&edited);
    update(None, rust.id).await.assert_redirect_to(&edited);
    Ok(())
}

#[laravel::test]
async fn an_update_of_the_parent_alone_checks_the_kept_choice(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let Categories {
        news, releases, tech, ..
    } = categories().await?;
    let post = create!(Post::factory() {
        user: &author,
        category_id: news.id,
        subcategory_id: releases.id,
    })
    .await?;
    let update = |category: i64| {
        app.halogen()
            .update::<PostResource>(
                post.id,
                FormData::new()
                    .set(Post::title, "Filed")
                    .set(Post::category_id, category),
            )
            .acting_as(&author)
    };

    // The post keeps Releases, which Tech doesn't offer.
    update(tech.id)
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("subcategory_id", "The selected subcategory is invalid.")]);
    app.assert_database_has(
        "posts",
        json!({ "id": post.id, "category_id": news.id, "subcategory_id": releases.id }),
    )
    .await;

    update(news.id)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    Ok(())
}
