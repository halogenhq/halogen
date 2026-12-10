//! Categories: a simple resource, created and edited in its list's modal, found by their slug,
//! which follows the name and keeps clear of the website's reserved paths, a name unique among the
//! top-level sections, the parent, which never nests a section under one of its own, the accent
//! color, the View modal and the posts count, and the list that holds every section on one page,
//! which the browser sorts and searches. The editors keep them.

use app::admin::resources::CategoryResource;
use app::models::{Category, Post, Role, User};
use halogen::action::{DeleteAction, DeleteBulkAction};
use halogen::testing::prelude::*;
use halogen::{ResourceIdentity, Status};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};

const LIST: &str = "/admin/forge/categories";

fn section(name: &str, slug: &str) -> FormData<Category> {
    FormData::new().set(Category::name, name).set(Category::slug, slug)
}

#[laravel::test]
async fn categories_are_found_by_their_slug(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("resource.recordRouteKeyName", "slug")
        .assert_can_see_table_records(["news"]);
    app.halogen()
        .tenant(&forge)
        .edit::<CategoryResource>("news")
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("recordModal.record.slug", "news")
        .equals("recordModal.record.name", "News");
    app.halogen()
        .tenant(&forge)
        .edit::<CategoryResource>(news.id)
        .acting_as_staff(&editor)
        .await
        .assert_not_found();

    app.halogen()
        .tenant(&forge)
        .update::<CategoryResource>("news", section("Latest news", "news"))
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.assert_database_has("categories", json!({ "id": news.id, "name": "Latest news" }))
        .await;
    app.halogen()
        .tenant(&forge)
        .call_action::<CategoryResource, DeleteAction>("news", ())
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to("/admin/forge/categories");
    app.assert_database_missing("categories", json!({ "id": news.id }))
        .await;

    // A bulk action finds its records by slug too, not by id.
    let first = create!(Category::factory() { name: "First", slug: "first" })
        .recycle(&forge)
        .await?;
    let second = create!(Category::factory() { name: "Second", slug: "second" })
        .recycle(&forge)
        .await?;
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<CategoryResource, DeleteBulkAction>(["first".to_owned(), second.id.to_string()], ())
        .acting_as_staff(&editor)
        .from("/admin/forge/categories")
        .await
        .assert_redirect_back();
    app.assert_database_missing("categories", json!({ "id": first.id }))
        .await;
    app.assert_database_has("categories", json!({ "id": second.id })).await;
    Ok(())
}

/// The list sends every section at once, without page sizes, and leaves its search to the browser:
/// the server lists them all whatever the query string searches, and hands the search back.
#[laravel::test]
async fn the_list_sends_every_section_for_the_browser_to_sort_and_search(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    for index in 0..12 {
        create!(Category::factory() { name: format!("Section {index}"), slug: format!("section-{index}") })
            .recycle(&forge)
            .await?;
    }

    app.halogen()
        .tenant(&forge)
        .search("section 3")
        .index::<CategoryResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.clientSide", true)
        .equals("resource.table.withoutPagination", true)
        .equals("query.search", "section 3")
        .has_count("records.data", 12)
        .missing("records.total");
    Ok(())
}

#[laravel::test]
async fn the_slug_follows_the_name_and_keeps_clear_of_reserved_paths(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<CategoryResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    let slug = create.form_field("slug");
    assert_eq!(slug["deriveFrom"], json!({ "field": "name", "using": "slug" }));
    assert_eq!(slug["hint"], "Follows the name until you edit it");
    assert_eq!(slug["prefix"], "/categories/");
    assert_eq!(
        slug["hintActions"][0]["transform"],
        json!({ "type": "set", "field": "slug", "from": "name", "using": "slug" }),
        "the browser derives the slug of the name again, after an edit, alone"
    );

    for slug in ["news", "feed", "search", "admin", "Not a slug", "/categories/guides"] {
        app.halogen()
            .tenant(&forge)
            .store::<CategoryResource>(section("Guides", slug))
            .acting_as_staff(&editor)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid(&["slug"]);
    }
    // The prefix is shown, not stored.
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Guides", "guides"))
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.assert_database_has("categories", json!({ "slug": "guides" })).await;
    // The slug that a Vietnamese name derives keeps its letters, and the rule takes it.
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Ngôn ngữ lập trình", "ngôn-ngữ-lập-trình"))
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    Ok(())
}

#[laravel::test]
async fn a_taken_slug_shows_as_the_editor_leaves_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<CategoryResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    assert_eq!(create.form_field("slug")["liveValidation"], true);
    assert_eq!(create.form_field("name").get("liveValidation"), None);

    // The browser asks about the slug alone, over Precognition, before the name is even typed.
    let validate = |slug: &str| {
        app.halogen()
            .tenant(&forge)
            .store::<CategoryResource>(section("", slug))
            .acting_as_staff(&editor)
            .header("accept", "application/json")
            .header("precognition", "true")
            .header("precognition-validate-only", "slug")
    };
    validate("news")
        .await
        .assert_status(422)
        .assert_json_path("errors.slug.0", "The slug has already been taken.")
        .assert_json_missing_path("errors.name");
    validate("guides")
        .await
        .assert_no_content()
        .assert_header("precognition-success", "true");
    assert_eq!(
        Category::query().count().await?,
        1,
        "a Precognition request writes nothing"
    );
    Ok(())
}

#[laravel::test]
async fn a_name_is_unique_among_the_top_level_categories(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;
    let events = create!(Category::factory() { name: "Events", slug: "events" })
        .recycle(&forge)
        .await?;
    create!(Category::factory() { name: "Releases", slug: "event-releases", parent_id: events.id })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("News", "more-news"))
        .acting_as_staff(&editor)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("name", "A top-level category already has this name.")]);

    // News › Releases and Events › Releases share a name.
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Releases", "news-releases").set(Category::parent_id, Some(news.id)))
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    // A category keeps its own name.
    app.halogen()
        .tenant(&forge)
        .update::<CategoryResource>("news", section("News", "news"))
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    Ok(())
}

#[laravel::test]
async fn the_parent_exists_and_is_another_category(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;
    let reviews = create!(Category::factory() { name: "Reviews", slug: "reviews" })
        .recycle(&forge)
        .await?;

    for parent in [news.id, 424_242] {
        app.halogen()
            .tenant(&forge)
            .update::<CategoryResource>("news", section("News", "news").set(Category::parent_id, Some(parent)))
            .acting_as_staff(&editor)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid(&["parent_id"]);
    }
    assert_eq!(Category::find_or_fail(news.id).await?.parent_id, None);

    // The few categories load as a tree as the field shows, without the one being edited.
    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<CategoryResource>("news")
        .acting_as_staff(&editor)
        .await;
    let page = edit.assert_halogen();
    assert_eq!(page.form_field("parent_id")["component"], "TreeSelect");
    assert_eq!(
        page.form_field("parent_id")["relationship"],
        json!({ "titleAttribute": "name", "preload": true, "ignoreRecord": true })
    );
    page.equals("recordModal.optionLabels", json!({}));
    let options = app
        .halogen()
        .tenant(&forge)
        .query([("record", "news")])
        .options::<CategoryResource>("parent_id")
        .acting_as_staff(&editor)
        .await
        .json();
    assert_eq!(
        options,
        json!([{ "value": reviews.id.to_string(), "label": "Reviews" }])
    );

    // The edit modal names the chosen parent before any search.
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Releases", "releases").set(Category::parent_id, Some(news.id)))
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.halogen()
        .tenant(&forge)
        .edit::<CategoryResource>("releases")
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("recordModal.record.parent_id", news.id)
        .equals("recordModal.optionLabels", json!({ "parent_id": "News" }));

    // Each category sits under its parent in the tree.
    let releases = Category::first_where(Category::slug.eq("releases"))
        .await?
        .expect("created");
    let options = app
        .halogen()
        .tenant(&forge)
        .query([("record", "reviews")])
        .options::<CategoryResource>("parent_id")
        .acting_as_staff(&editor)
        .await
        .json();
    assert_eq!(
        options,
        json!([
            { "value": news.id.to_string(), "label": "News" },
            { "value": releases.id.to_string(), "label": "Releases", "parent": news.id.to_string() },
        ])
    );
    Ok(())
}

#[laravel::test]
async fn a_category_never_nests_under_a_section_of_its_own(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;
    let releases = create!(Category::factory() { name: "Releases", slug: "releases", parent_id: news.id })
        .recycle(&forge)
        .await?;
    let archive = create!(Category::factory() { name: "Archive", slug: "archive", parent_id: releases.id })
        .recycle(&forge)
        .await?;
    let reviews = create!(Category::factory() { name: "Reviews", slug: "reviews" })
        .recycle(&forge)
        .await?;

    // The tree leaves them out in the browser, and the server refuses a crafted write that names a
    // section under the category, however deep, since it would close a loop out of the tree.
    for below in [releases.id, archive.id] {
        app.halogen()
            .tenant(&forge)
            .update::<CategoryResource>("news", section("News", "news").set(Category::parent_id, Some(below)))
            .acting_as_staff(&editor)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid(&["parent_id"]);
    }
    assert_eq!(Category::find_or_fail(news.id).await?.parent_id, None);

    // A section moves under any other, and one that sits under it moves out from under it.
    app.halogen()
        .tenant(&forge)
        .update::<CategoryResource>(
            "news",
            section("News", "news").set(Category::parent_id, Some(reviews.id)),
        )
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.halogen()
        .tenant(&forge)
        .update::<CategoryResource>(
            "archive",
            section("Archive", "archive").set(Category::parent_id, Some(news.id)),
        )
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    assert_eq!(Category::find_or_fail(news.id).await?.parent_id, Some(reviews.id));
    assert_eq!(Category::find_or_fail(archive.id).await?.parent_id, Some(news.id));
    Ok(())
}

#[laravel::test]
async fn a_select_finds_a_category_by_its_key_and_its_pages_by_its_slug(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;
    let categories = CategoryResource::new();

    // A relationship select holds a category's key, which an option form's URL carries, and the
    // resource finds the category's pages by its slug, among The Forge's sections.
    app.halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            assert_eq!(
                categories.route_key_of(&editor, &news.id.to_string()).await?.as_deref(),
                Some("news")
            );
            assert_eq!(categories.route_key_of(&editor, "424242").await?, None);
            assert_eq!(categories.route_key_of(&editor, "news").await?, None);
            Ok(())
        })
        .await?;
    // Outside a tenant, no section is reached.
    assert_eq!(categories.route_key_of(&editor, &news.id.to_string()).await?, None);
    Ok(())
}

#[laravel::test]
async fn the_accent_is_a_hex_color(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;

    let create = app
        .halogen()
        .tenant(&forge)
        .create::<CategoryResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    let color = create.form_field("color");
    assert_eq!(color["component"], "ColorPicker");
    // The website theme's accents, which a section picks from.
    assert_eq!(color["swatches"][0], "#1d4ed8");

    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Guides", "guides").set(Category::color, Some("orange".to_owned())))
        .acting_as_staff(&editor)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["color"]);
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Guides", "guides").set(Category::color, Some("#f59e0b".to_owned())))
        .acting_as_staff(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.assert_database_has("categories", json!({ "slug": "guides", "color": "#f59e0b" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_category_shows_in_a_modal_from_its_row_with_its_accent_and_posts_count(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = create!(Category::factory() { name: "News", slug: "news", color: Some("#2563eb".to_owned()) })
        .recycle(&forge)
        .await?;
    let author = staff(Role::Author).await?;
    for title in ["One", "Two"] {
        create!(Post::factory() { user: &author, title: title, category_id: news.id })
            .recycle(&forge)
            .await?;
    }

    app.halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.recordActions.0.group.0.name", "view")
        .equals("resource.table.recordActions.0.group.0.inModal", true)
        .missing("resource.table.recordActions.0.group.1.inModal")
        .equals(
            "recordActions.news.view",
            json!({ "url": "http://localhost/admin/forge/categories/news" }),
        )
        .equals("resource.table.columns.2.component", "ColorColumn")
        .equals("resource.table.columns.2.copyable", true)
        .equals("records.data.0.color", "#2563eb")
        .equals("resource.table.columns.3.name", "posts_count")
        .equals("records.data.0.posts_count", 2);
    Ok(())
}

#[laravel::test]
async fn the_editors_keep_the_sections(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let contributor = staff(Role::Contributor).await?;
    create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .equals("canCreate", false)
        .assert_can_see_table_records(["news"]);
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Guides", "guides"))
        .acting_as_staff(&author)
        .from("/admin/forge/categories")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The editors keep the sections.");
    app.halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_staff(&contributor)
        .await
        .assert_forbidden();
    app.assert_database_missing("categories", json!({ "slug": "guides" }))
        .await;
    Ok(())
}
