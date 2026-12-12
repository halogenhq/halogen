//! How the post form behaves: fields that depend on the role or on other fields, the selects whose
//! options come from the server, and the tags it syncs through the join table.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::admin::resources::PostResource;
use app::models::{Category, Post, Stage, Tag, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::edit_of;
use crate::support::ActingAsStaff;
use crate::support::{draft, forge, new_post};

#[laravel::test]
async fn the_edit_page_shows_whose_post_it_is(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&contributor)
        .await;
    let page = page.assert_halogen();
    assert!(page.form_field("user_id").get("default").is_none());
    page.equals("optionLabels", json!({}));

    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(json!({ "title": "Mine" }))
        .acting_as_staff(&contributor)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Mine")).await?.expect("created");
    assert_eq!(post.user_id, contributor.id);

    // The author shows read-only: Change author hands the post over.
    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&contributor)
        .await
        .assert_halogen();
    assert_eq!(page.form_field("user_id")["readOnly"], true);
    page.equals("optionLabels", json!({ "user_id": contributor.name }));
    Ok(())
}

#[laravel::test]
async fn a_post_published_without_a_date_goes_out_now(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let before = laravel::now().timestamp();

    // `mutate_before_create` dates it once the input is valid, before the model's setters run.
    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(json!({ "title": "Out now", "published": true, "published_at": null }))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Out now")).await?.expect("created");
    assert!(post.published_at.expect("dated") >= before);

    // A draft keeps no date.
    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(json!({ "title": "Not yet", "published": false }))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let draft = Post::first_where(Post::title.eq("Not yet")).await?.expect("created");
    assert_eq!(draft.published_at, None);
    Ok(())
}

#[laravel::test]
async fn a_post_without_a_reading_time_opens_with_an_estimate(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let words = "word ".repeat(450);
    let untimed = create!(Post::factory() { user: &editor, content: format!("<p>{words}</p>") })
        .recycle(&forge)
        .await?;
    let timed = create!(Post::factory() { user: &editor, reading_time: 7 })
        .recycle(&forge)
        .await?;

    // `mutate_before_fill` estimates 450 words at three minutes; a save keeps what the form shows.
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(untimed.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("record.reading_time", 3);
    assert_eq!(
        Post::find_or_fail(untimed.id).await?.reading_time,
        None,
        "filling writes nothing"
    );
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(timed.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("record.reading_time", 7);
    Ok(())
}

#[laravel::test]
async fn only_editors_see_and_write_whether_a_post_is_featured(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;

    app.halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&contributor)
        .await
        .assert_halogen()
        .assert_form_field_does_not_exist("featured");
    app.halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_form_field_exists("featured");

    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(
            json!({ "user_id": contributor.id, "title": "Pinned?", "featured": "not a boolean" }),
        )
        .acting_as_staff(&contributor)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Pinned?")).await?.expect("created");
    assert!(!post.featured, "the field is neither validated nor written");

    let post = create!(Post::factory() { user: &contributor, title: "Featured", featured: true })
        .recycle(&forge)
        .await?;
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&contributor)
        .await
        .assert_halogen()
        .missing("record.featured");
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::featured, false))
        .acting_as_staff(&contributor)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert!(Post::find_or_fail(post.id).await?.featured, "the column is unchanged");
    Ok(())
}

#[laravel::test]
async fn only_admins_see_and_set_a_writers_fee(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = User::factory().has(User::publications, &forge).admin().create().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory() { user: &editor, fee: 1_500_000 })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_form_field_does_not_exist("fee")
        .missing("record.fee");
    app.halogen()
        .tenant(&forge)
        .update_raw::<PostResource>(post.id, json!({ "title": post.title, "fee": 0 }))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.fee, Some(1_500_000));

    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen();
    edit.equals("record.fee", 1_500_000);
    assert_eq!(edit.form_field("fee")["currency"], "VND");
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::fee, 2_000_000))
        .acting_as_staff(&admin)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.fee, Some(2_000_000));
    Ok(())
}

#[laravel::test]
async fn a_writers_fee_reads_in_the_admins_language_and_posts_as_a_number(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = create!(User::factory().has(User::publications, &forge).admin() { locale: "vi" }).await?;
    let post = create!(Post::factory() { fee: 1_500_000 }).recycle(&forge).await?;
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(post.id);

    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen();
    page.equals("panel.formattingLocale", "vi");
    let fee = page.form_field("fee");
    assert_eq!(
        (&fee["currency"], fee.get("mask"), fee.get("suffix")),
        (&json!("VND"), None, None)
    );

    // The input reads "2.500.000" in Vietnamese and writes the number it reads.
    app.halogen()
        .tenant(&forge)
        .update_raw::<PostResource>(post.id, json!({ "title": post.title, "fee": 2_500_000 }))
        .acting_as_staff(&admin)
        .await
        .assert_redirect_to(&edit);
    assert_eq!(Post::find_or_fail(post.id).await?.fee, Some(2_500_000));

    // Text that the locale can't read reaches the server as it was typed, and is no number.
    app.halogen()
        .tenant(&forge)
        .update_raw::<PostResource>(post.id, json!({ "title": post.title, "fee": "3.000.000" }))
        .acting_as_staff(&admin)
        .submitted_from(&edit)
        .await
        .assert_redirect_back_with_errors(&["fee"]);
    assert_eq!(Post::find_or_fail(post.id).await?.fee, Some(2_500_000));
    Ok(())
}

#[laravel::test]
async fn writers_see_the_reviewer_an_editor_chose_but_cant_change_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let post = create!(Post::factory() {
        user: &contributor,
        title: "Reviewed",
        stage: Stage::InReview,
        reviewer_id: editor.id,
    })
    .recycle(&forge)
    .await?;

    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&contributor)
        .await
        .assert_halogen();
    edit.assert_form_field_read_only("reviewer_id")
        .equals("record.reviewer_id", editor.id);
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::reviewer_id, None))
        .acting_as_staff(&contributor)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.reviewer_id, Some(editor.id));
    // A read-only select shows its choice from the option labels, so its options stay closed.
    app.halogen()
        .tenant(&forge)
        .options::<PostResource>("reviewer_id")
        .acting_as_staff(&contributor)
        .await
        .assert_forbidden();

    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    assert!(edit.form_field("reviewer_id").get("readOnly").is_none());
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::reviewer_id, None))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.reviewer_id, None);
    Ok(())
}

#[laravel::test]
async fn the_reviewer_is_verified_staff_found_by_name_or_email(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor =
        create!(User::factory().has(User::publications, &forge) { name: "Eve Editor", email: "eve@editor.example" })
            .await?;
    let unverified =
        create!(User::factory().has(User::publications, &forge).unverified() { name: "Uma Unverified", email: "uma@editor.example" }).await?;

    let options = |search: &str| {
        app.halogen()
            .tenant(&forge)
            .search(search)
            .options::<PostResource>("reviewer_id")
            .acting_as_staff(&editor)
    };
    assert_eq!(
        options("eve@").await.assert_ok().json(),
        json!([{ "value": editor.id.to_string(), "label": "Eve Editor (eve@editor.example)" }])
    );
    assert_eq!(options("Uma").await.assert_ok().json(), json!([]));

    // A write may only choose a reviewer that the select offers.
    let post = create!(Post::factory() { user: &editor, title: "Reviewed", stage: Stage::InReview })
        .recycle(&forge)
        .await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::reviewer_id, unverified.id))
        .acting_as_staff(&editor)
        .await
        .assert_unprocessable()
        .assert_invalid(&["reviewer_id"]);
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::reviewer_id, editor.id))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.reviewer_id, Some(editor.id));

    // The edit page labels the reviewer as the options do.
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("optionLabels.reviewer_id", "Eve Editor (eve@editor.example)");
    Ok(())
}

#[laravel::test]
async fn the_reviewer_shows_while_the_post_is_in_review_or_ready(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    assert_eq!(
        create.form_field("reviewer_id")["visibleWhen"],
        json!({ "op": "isIn", "field": "stage", "values": ["in_review", "ready"] })
    );
    create.assert_form_field_hidden("reviewer_id");

    // A draft has no reviewer to write.
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&editor, "Draft").set(Post::reviewer_id, editor.id))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let draft = Post::first_where(Post::title.eq("Draft")).await?.expect("created");
    assert_eq!(draft.reviewer_id, None);
    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(
            new_post(&editor, "In review")
                .set(Post::stage, Stage::InReview)
                .set(Post::reviewer_id, editor.id),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let reviewed = Post::first_where(Post::title.eq("In review")).await?.expect("created");
    assert_eq!(reviewed.reviewer_id, Some(editor.id));
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(reviewed.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_form_field_visible("reviewer_id");
    Ok(())
}

#[laravel::test]
async fn the_publication_time_shows_only_while_published(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    assert_eq!(
        create.form_field("published_at")["visibleWhen"],
        json!({ "op": "isTrue", "field": "published" })
    );
    assert!(create.form_field("published").get("visibleWhen").is_none());
    create.assert_form_field_hidden("published_at");

    let published = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(published.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .assert_form_field_visible("published_at");
    Ok(())
}

#[laravel::test]
async fn a_create_ignores_and_drops_a_hidden_field(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let store = |published: bool, published_at: &str| {
        app.halogen()
            .tenant(&forge)
            .store_raw::<PostResource>(json!({
                "user_id": editor.id,
                "title": if published { "Live" } else { "Draft" },
                "published": published,
                "published_at": published_at,
            }))
            .acting_as_staff(&editor)
    };

    store(false, "not a timestamp").await.assert_redirect_contains("/edit");
    let draft = Post::first_where(Post::title.eq("Draft")).await?.expect("created");
    assert!(!draft.published);
    assert_eq!(draft.published_at, None, "a hidden field isn't written");

    store(true, "not a timestamp")
        .await
        .assert_unprocessable()
        .assert_invalid(&["published_at"]);
    store(true, "2026-12-02T10:00:00Z")
        .await
        .assert_redirect_contains("/edit");
    let live = Post::first_where(Post::title.eq("Live")).await?.expect("created");
    let at: Timestamp = "2026-12-02T10:00:00Z".parse().expect("a valid timestamp");
    assert_eq!(live.published_at, Some(at));
    Ok(())
}

#[laravel::test]
async fn an_update_keeps_the_value_of_a_hidden_field(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;
    let at = post.published_at;
    assert!(at.is_some(), "a published post has a date");
    let republished_at: Timestamp = "2026-12-03T08:00:00Z".parse().expect("a valid timestamp");

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "Unpublished")
                .set(Post::published, false)
                .set(Post::published_at, None),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    let unpublished = Post::find_or_fail(post.id).await?;
    assert!(!unpublished.published);
    assert_eq!(
        unpublished.published_at, at,
        "the hidden field submits nothing, so the record keeps its value"
    );

    app.halogen()
        .tenant(&forge)
        .update_raw::<PostResource>(
            post.id,
            json!({ "title": post.title, "excerpt": post.excerpt, "published": false, "published_at": "tomorrow" }),
        )
        .acting_as_staff(&editor)
        .submitted_from(&app.halogen().tenant(&forge).edit_url::<PostResource>(post.id))
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "Republished")
                .set(Post::published, true)
                .set(Post::published_at, Some(republished_at)),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    let republished = Post::find_or_fail(post.id).await?;
    assert!(republished.published);
    assert_eq!(
        republished.published_at,
        Some(republished_at),
        "a shown field writes its value"
    );
    Ok(())
}

#[laravel::test]
async fn the_author_is_one_of_the_staff_the_user_may_list(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor =
        create!(User::factory().has(User::publications, &forge) { name: "Zoe Editor", email: "zoe@example.com" })
            .await?;
    let ann = create!(User::factory().has(User::publications, &forge).author() { name: "Ann Writer", email: "ann@example.com" }).await?;
    let bob = create!(User::factory().has(User::publications, &forge).contributor() { name: "Bob Freelance", email: "bob@example.com" }).await?;
    let moderator = create!(User::factory().has(User::publications, &forge).moderator() { name: "Mo Moderator", email: "mo@example.com" }).await?;

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    let author = create.form_field("user_id");
    assert_eq!(author["relationship"], json!({ "titleAttribute": "name" }));
    assert!(author.get("options").is_none(), "the options come from the endpoint");

    let labels = |options: Value| -> Vec<Value> {
        options
            .as_array()
            .expect("a list of options")
            .iter()
            .map(|option| option["label"].clone())
            .collect()
    };
    let all = app
        .halogen()
        .tenant(&forge)
        .options::<PostResource>("user_id")
        .acting_as_staff(&editor)
        .await;
    assert_eq!(
        labels(all.assert_ok().json()),
        ["Ann Writer", "Bob Freelance", "Mo Moderator", "Zoe Editor"],
        "ordered by title"
    );
    let found = app
        .halogen()
        .tenant(&forge)
        .search("free")
        .options::<PostResource>("user_id")
        .acting_as_staff(&editor)
        .await
        .json();
    assert_eq!(
        found,
        json!([{ "value": bob.id.to_string(), "label": "Bob Freelance" }])
    );
    let none = app
        .halogen()
        .tenant(&forge)
        .search("nobody")
        .options::<PostResource>("user_id")
        .acting_as_staff(&editor)
        .await
        .json();
    assert_eq!(none, json!([]));

    // Writers reach only their own staff record, and moderators have no staff list.
    let own = app
        .halogen()
        .tenant(&forge)
        .options::<PostResource>("user_id")
        .acting_as_staff(&ann)
        .await;
    assert_eq!(labels(own.assert_ok().json()), ["Ann Writer"]);
    app.halogen()
        .tenant(&forge)
        .options::<PostResource>("user_id")
        .acting_as_staff(&moderator)
        .await
        .assert_forbidden();

    // Only the selects whose options come from the server have options.
    for field in ["title", "stage"] {
        app.halogen()
            .tenant(&forge)
            .options::<PostResource>(field)
            .acting_as_staff(&editor)
            .await
            .assert_not_found();
    }
    app.get("/admin/forge/nothing/fields/user_id/options")
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    let post = create!(Post::factory() { user: &editor }).recycle(&forge).await?;
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("optionLabels", json!({ "user_id": "Zoe Editor" }));
    Ok(())
}

struct Sections {
    news: Category,
    releases: Category,
    interviews: Category,
    tutorials: Category,
    databases: Category,
}

async fn sections() -> laravel::Result<Sections> {
    let forge = forge().await?;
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
    let child = |name: &'static str, parent: i64| {
        Category::create()
            .publication_id(forge.id)
            .name(name)
            .slug(name.to_lowercase())
            .parent_id(parent)
    };
    Ok(Sections {
        releases: child("Releases", news.id).await?,
        interviews: child("Interviews", news.id).await?,
        databases: child("Databases", tutorials.id).await?,
        news,
        tutorials,
    })
}

fn option(category: &Category) -> Value {
    json!({ "value": category.id.to_string(), "label": category.name })
}

#[laravel::test]
async fn the_subcategories_are_the_categorys_children(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let Sections {
        news,
        releases,
        interviews,
        tutorials,
        databases,
    } = sections().await?;

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    let subcategory = create.form_field("subcategory_id");
    assert_eq!(subcategory["optionsFrom"], "category_id");
    assert!(
        subcategory.get("options").is_none(),
        "the options come from the endpoint"
    );

    let options = |parent: Option<String>| {
        let panel = app.halogen().tenant(&forge);
        let panel = match parent {
            Some(parent) => panel.query([("parent", parent)]),
            None => panel,
        };
        panel.options::<PostResource>("subcategory_id").acting_as_staff(&editor)
    };
    assert_eq!(
        options(Some(news.id.to_string())).await.json(),
        json!([option(&interviews), option(&releases)]),
        "ordered by name"
    );
    assert_eq!(
        options(Some(tutorials.id.to_string())).await.json(),
        json!([option(&databases)])
    );
    assert_eq!(options(Some(databases.id.to_string())).await.json(), json!([]));
    assert_eq!(options(None).await.json(), json!([]));
    assert_eq!(options(Some("nothing".into())).await.json(), json!([]));
    app.halogen()
        .tenant(&forge)
        .query([("parent", news.id)])
        .options::<PostResource>("title")
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_create_chooses_among_the_subcategories_of_the_category_it_writes(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let Sections {
        news,
        releases,
        databases,
        ..
    } = sections().await?;
    let store = |title: &str, category: Option<i64>, subcategory: Option<i64>| {
        app.halogen()
            .tenant(&forge)
            .store::<PostResource>(
                new_post(&editor, title)
                    .set(Post::category_id, category)
                    .set(Post::subcategory_id, subcategory),
            )
            .acting_as_staff(&editor)
    };

    store("Elsewhere", Some(news.id), Some(databases.id))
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
async fn an_update_checks_the_subcategory_against_the_category(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let Sections {
        news,
        releases,
        tutorials,
        databases,
        ..
    } = sections().await?;
    let post = create!(Post::factory() {
        user: &editor,
        category_id: news.id,
        subcategory_id: releases.id,
    })
    .recycle(&forge)
    .await?;
    let update = |category: Option<i64>, subcategory: i64| {
        let mut input = edit_of(&post).set(Post::subcategory_id, subcategory);
        if let Some(category) = category {
            input = input.set(Post::category_id, category);
        }
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(post.id, input)
            .acting_as_staff(&editor)
    };
    let edited = format!("/admin/forge/posts/{}/edit", post.id);

    // A new category doesn't offer the subcategory of the old one.
    update(Some(tutorials.id), releases.id)
        .await
        .assert_unprocessable()
        .assert_invalid(&["subcategory_id"]);
    // An input that leaves the category out is checked against the post's.
    update(None, databases.id)
        .await
        .assert_unprocessable()
        .assert_invalid(&["subcategory_id"]);
    app.assert_database_has(
        "posts",
        json!({ "id": post.id, "category_id": news.id, "subcategory_id": releases.id }),
    )
    .await;

    update(Some(tutorials.id), databases.id)
        .await
        .assert_redirect_to(&edited);
    app.assert_database_has(
        "posts",
        json!({ "id": post.id, "category_id": tutorials.id, "subcategory_id": databases.id }),
    )
    .await;

    // A subcategory moved to another category since stays on a save that keeps both.
    Category::find_or_fail(databases.id)
        .await?
        .update()
        .parent_id(news.id)
        .await?;
    update(Some(tutorials.id), databases.id)
        .await
        .assert_redirect_to(&edited);
    update(None, databases.id).await.assert_redirect_to(&edited);

    // A save of the category alone checks the subcategory the post keeps.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::category_id, news.id))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(&edited);
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::category_id, tutorials.id))
        .acting_as_staff(&editor)
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("subcategory_id", "The selected subcategory is invalid.")]);
    Ok(())
}

/// The names of the tags that the post links, by name.
async fn tag_names(post: &Post) -> laravel::Result<Vec<String>> {
    let tags = post.tags().query().order_by(Tag::name).get().await?;
    Ok(tags.into_iter().map(|tag| tag.name).collect())
}

async fn tags() -> laravel::Result<[Tag; 3]> {
    let forge = forge().await?;
    Ok([
        create!(Tag {
            publication: &forge,
            name: "Rust",
            handle: "rust"
        })
        .await?,
        create!(Tag {
            publication: &forge,
            name: "Laravel",
            handle: "laravel"
        })
        .await?,
        create!(Tag {
            publication: &forge,
            name: "React",
            handle: "react"
        })
        .await?,
    ])
}

#[laravel::test]
async fn the_tags_select_syncs_the_chosen_tags_through_the_join_table(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let [rust, laravel, react] = tags().await?;

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    let field = create.form_field("tags");
    assert_eq!(field["component"], "Select");
    assert_eq!(field["multiple"], true);
    assert_eq!(field["relationship"], json!({ "titleAttribute": "name" }));
    assert_eq!(field["default"], json!([]));
    assert!(field.get("options").is_none(), "the options come from the endpoint");
    let options = app
        .halogen()
        .tenant(&forge)
        .search("r")
        .options::<PostResource>("tags")
        .acting_as_staff(&editor)
        .await
        .json();
    let labels: Vec<&Value> = options
        .as_array()
        .expect("options")
        .iter()
        .map(|option| &option["label"])
        .collect();
    assert_eq!(labels, ["Laravel", "React", "Rust"], "ordered by title");

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&editor, "Tagged").set_relationship(Post::tags, [rust.id, react.id]))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Tagged")).await?.expect("created");
    assert_eq!(tag_names(&post).await?, ["React", "Rust"]);

    // The edit page starts with the linked records, labelled before any search.
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("record.tags", json!([rust.id.to_string(), react.id.to_string()]))
        .equals(
            "optionLabels.tags",
            json!([
                { "value": rust.id.to_string(), "label": "Rust" },
                { "value": react.id.to_string(), "label": "React" },
            ]),
        );

    // A save links exactly the chosen records, and one that leaves the field out keeps them.
    let update = |input: FormData<Post>| {
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(post.id, input)
            .acting_as_staff(&editor)
    };
    let renamed = || FormData::new().set(Post::title, "Renamed");
    update(renamed().set_relationship(Post::tags, [laravel.id, rust.id]))
        .await
        .assert_redirect_to(format!("/admin/forge/posts/{}/edit", post.id));
    assert_eq!(tag_names(&post).await?, ["Laravel", "Rust"]);
    update(renamed()).await.assert_redirect_contains("/edit");
    assert_eq!(tag_names(&post).await?, ["Laravel", "Rust"]);
    update(renamed().set_relationship(Post::tags, Vec::<i64>::new()))
        .await
        .assert_redirect_contains("/edit");
    assert!(tag_names(&post).await?.is_empty());

    update(renamed().set_relationship(Post::tags, [rust.id, 999_999]))
        .await
        .assert_unprocessable()
        .assert_invalid(&["tags"]);
    for tags in [json!(["x"]), json!(rust.id), json!([null])] {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(post.id, json!({ "title": post.title, "tags": tags }))
            .acting_as_staff(&editor)
            .await
            .assert_unprocessable()
            .assert_invalid(&["tags"]);
    }
    update(renamed().set_relationship(Post::tags, [999_999]))
        .await
        .assert_invalid_messages(&[("tags", "The selected tags is invalid.")]);
    assert!(tag_names(&post).await?.is_empty());
    app.assert_database_count("post_tag", 0).await;
    Ok(())
}

#[laravel::test]
async fn the_tags_load_a_page_at_a_time_with_their_total(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    for number in 1..=55 {
        Tag::create()
            .publication_id(forge.id)
            .name(format!("Tag {number:02}"))
            .handle(format!("tag-{number:02}"))
            .await?;
    }
    let page = |search: &str, page: u64| {
        app.halogen()
            .tenant(&forge)
            .search(search)
            .query([("page", page)])
            .options::<PostResource>("tags")
            .acting_as_staff(&editor)
    };
    let labels = |options: &[halogen::schema::SelectOption]| -> Vec<String> {
        options.iter().map(|option| option.label.clone()).collect()
    };

    let first = page("", 1).await.assert_option_page();
    assert_eq!(
        (first.current_page, first.last_page, first.per_page, first.total),
        (1, 2, 50, 55)
    );
    assert_eq!(first.options.len(), 50);
    assert_eq!(first.options[0].label, "Tag 01");
    let second = page("", 2).await.assert_option_page();
    assert_eq!(
        labels(&second.options),
        ["Tag 51", "Tag 52", "Tag 53", "Tag 54", "Tag 55"]
    );

    // The total is what the search finds.
    let found = page("Tag 5", 1).await.assert_option_page();
    assert_eq!((found.total, found.last_page), (6, 1));
    assert_eq!(labels(&found.options)[0], "Tag 50");

    // Without a page, the options are the first page's, as one list.
    let list = app
        .halogen()
        .tenant(&forge)
        .options::<PostResource>("tags")
        .acting_as_staff(&editor)
        .await
        .assert_options();
    assert_eq!(list.len(), 50);
    Ok(())
}

#[laravel::test]
async fn a_hundred_thousand_tags_are_a_422_before_any_is_read(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let [rust, laravel, react] = tags().await?;
    let post = create!(Post::factory() { user: &editor, title: "Tagged" })
        .recycle(&forge)
        .await?;
    let update = |tags: Value| {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(post.id, json!({ "title": post.title, "tags": tags }))
            .acting_as_staff(&editor)
    };

    // 100k keys, a 1.9 MB body, are refused before any of them reaches a query.
    let widest = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&widest);
    laravel::db::listen(move |query| {
        seen.fetch_max(query.bindings.len(), Ordering::SeqCst);
    });
    let keys: Vec<String> = (0..100_000).map(|key| key.to_string()).collect();
    update(json!(keys))
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("tags", "The tags field has more than 500 items.")]);
    assert!(widest.load(Ordering::SeqCst) < 500);

    // Up to the cap, repeated keys count as one, and every new tag is checked in one query.
    let mut repeated = vec![rust.id; 400];
    repeated.extend([laravel.id, react.id]);
    update(json!(repeated)).await.assert_redirect_contains("/edit");
    assert_eq!(tag_names(&post).await?, ["Laravel", "React", "Rust"]);
    app.assert_database_count("post_tag", 3).await;
    Ok(())
}

#[laravel::test]
async fn a_contributor_who_lists_no_tags_keeps_the_ones_an_editor_chose(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let [rust, laravel, _] = tags().await?;
    let post = create!(Post::factory() { user: &contributor, title: "Mine" })
        .recycle(&forge)
        .await?;
    post.tags().sync([rust.id]).await?;

    app.halogen()
        .tenant(&forge)
        .options::<PostResource>("tags")
        .acting_as_staff(&contributor)
        .await
        .assert_forbidden();
    let update = |tags: Vec<i64>| {
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(post.id, edit_of(&post).set_relationship(Post::tags, tags))
            .acting_as_staff(&contributor)
    };
    update(vec![laravel.id])
        .await
        .assert_unprocessable()
        .assert_invalid(&["tags"]);
    update(vec![rust.id]).await.assert_redirect_contains("/edit");
    assert_eq!(tag_names(&post).await?, ["Rust"]);
    update(vec![]).await.assert_redirect_contains("/edit");
    assert!(tag_names(&post).await?.is_empty(), "removing a tag needs no listing");
    Ok(())
}

/// The post's `after_save` hook runs after the tags are synced, and refuses a title whose address
/// another post has: the tags roll back with the post, on every engine.
#[laravel::test]
async fn a_save_that_a_hook_refuses_rolls_the_tag_sync_back(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let [rust, laravel, _] = tags().await?;
    draft(&editor, "Taken").await?;
    let post = create!(Post::factory() { user: &editor, title: "Kept" })
        .recycle(&forge)
        .await?;
    post.tags().sync([rust.id]).await?;
    let refused = "Another post already has the address \"taken\". Choose another title.";

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&editor, "Taken").set_relationship(Post::tags, [laravel.id]))
        .acting_as_staff(&editor)
        .from("/admin/forge/posts/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, refused);
    assert_eq!(Post::query().filter(Post::title.eq("Taken")).count().await?, 1);
    app.assert_database_missing("post_tag", json!({ "tag_id": laravel.id }))
        .await;

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            post.id,
            edit_of(&post)
                .set(Post::title, "Taken")
                .set_relationship(Post::tags, [laravel.id]),
        )
        .acting_as_staff(&editor)
        .from(&format!("/admin/forge/posts/{}/edit", post.id))
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, refused);
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Kept");
    assert_eq!(tag_names(&post).await?, ["Rust"], "the detach rolled back too");
    Ok(())
}

#[laravel::test]
async fn a_create_link_fills_only_the_fields_that_the_writer_may_change(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let contributor = User::factory()
        .has(User::publications, &forge)
        .contributor()
        .create()
        .await?;
    let admin = User::factory().has(User::publications, &forge).admin().create().await?;
    let url = format!(
        "{}?fill[title]=Pitch&fill[reading_time]=5&fill[fee]=500&fill[published]=1&fill[featured]=1\
         &fill[user_id]={}&fill[unknown]=x",
        app.halogen().tenant(&forge).create_url::<PostResource>(),
        admin.id,
    );

    // A contributor can't see the fee or the featured flag, nor publish, and no one chooses the
    // author.
    let page = app.get(&url).acting_as_staff(&contributor).await;
    let page = page.assert_halogen();
    assert_eq!(page.form_field("title")["default"], "Pitch");
    assert_eq!(
        page.form_field("reading_time")["default"],
        5,
        "the text is read as the column's number"
    );
    assert_ne!(
        page.form_field("published")["default"],
        true,
        "a field they can't change keeps its own"
    );
    for hidden in ["fee", "featured"] {
        page.assert_form_field_does_not_exist(hidden);
    }
    assert!(
        page.form_field("user_id").get("default").is_none(),
        "the server sets the author"
    );
    page.equals("optionLabels", json!({}));

    // An admin sees and changes them, and a value that isn't one of its column's is left out.
    let url = format!("{url}&fill[expires_on]=soon");
    let page = app.get(&url).acting_as_staff(&admin).await;
    let page = page.assert_halogen();
    assert_eq!(page.form_field("fee")["default"], 500);
    assert_eq!(page.form_field("published")["default"], true);
    assert_eq!(page.form_field("featured")["default"], true);
    assert!(page.form_field("expires_on").get("default").is_none());
    Ok(())
}

#[laravel::test]
async fn saving_a_live_post_says_that_readers_see_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory()
        .has(User::publications, &forge)
        .editor()
        .create()
        .await?;
    let post = create!(Post::factory() { user: &editor, title: "Rust 2027", published: true })
        .recycle(&forge)
        .await?;
    let view = laravel::url::to(&app.halogen().tenant(&forge).show_url::<PostResource>(post.id));
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post))
        .acting_as_staff(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(
            halogen::Notification::new("Post saved")
                .status(Status::Success)
                .body("Rust 2027 is live: readers see this version now.")
                .actions([halogen::NotificationAction::new("View").url(view)]),
        );
    Ok(())
}
