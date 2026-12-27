//! Categories: a simple resource, created and edited in its list's modal, found by their slug,
//! which follows the name and keeps clear of the website's reserved paths, a name unique among the
//! top-level sections, the parent, which leaves the menu two levels, and the list that holds every
//! section on one page, which the browser sorts and searches. The editors keep them.

use app::admin::resources::CategoryResource;
use app::models::{Category, CategoryPolicy, Post, Role, User};
use app::policies::AdminPolicy;
use halogen::action::{DeleteAction, DeleteBulkAction};
use halogen::macro_support::ResourceCapabilities;
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, Status};
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::support::{Queries, forge, staff};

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
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("resource.recordRouteKeyName", "slug")
        .assert_can_see_table_records(["news"])
        .equals(
            "recordActions.news.view",
            json!({ "url": "http://localhost/admin/forge/categories/news" }),
        );
    app.halogen()
        .tenant(&forge)
        .edit::<CategoryResource>("news")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("recordModal.record.slug", "news")
        .equals("recordModal.record.name", "News");
    app.halogen()
        .tenant(&forge)
        .edit::<CategoryResource>(news.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();

    app.halogen()
        .tenant(&forge)
        .update::<CategoryResource>("news", section("Latest news", "news"))
        .acting_as_past_challenge(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.assert_database_has("categories", json!({ "id": news.id, "name": "Latest news" }))
        .await;
    app.halogen()
        .tenant(&forge)
        .call_action::<CategoryResource, DeleteAction>("news", ())
        .acting_as_past_challenge(&editor)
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
        .acting_as_past_challenge(&editor)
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
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("resource.table.clientSide", true)
        .equals("resource.table.withoutPagination", true)
        .equals("query.search", "section 3")
        .has_count("records.data", 12)
        .missing("records.total");
    Ok(())
}

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "sections")]
impl halogen::ResourceHooks for BriefSectionResource {
    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((TextColumn::new(Category::name).searchable_individually(),))
            .client_side()
    }
}

struct Brief;

impl PanelId for Brief {
    const ID: &'static str = "brief";
}

fn with_brief() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(AdminPolicy::view_panel)
                    .id::<Brief>()
                    .path("/brief")
                    .renderer::<React>()
                    .resource::<BriefSectionResource>(),
            );
        })
        .create()
}

#[laravel::test(app = with_brief)]
async fn a_columns_own_search_of_a_client_side_table_is_the_browsers(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    for (name, slug) in [("News", "news"), ("Opinion", "opinion")] {
        create!(Category::factory() { name, slug }).recycle(&forge).await?;
    }

    app.get("/brief/sections?search_columns[name]=opinion")
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals("query.searchColumns", json!({ "name": "opinion" }))
        .has_count("records.data", 2);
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
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .resource::<CategoryResource>();
    let slug = create.form_field(Category::slug);
    assert_eq!(slug["deriveFrom"], json!({ "field": "name", "using": "slug" }));
    assert_eq!(slug["hint"], "Created from the name");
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
            .acting_as_past_challenge(&editor)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid(&["slug"]);
    }
    // The prefix is shown, not stored.
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Guides", "guides"))
        .acting_as_past_challenge(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.assert_database_has("categories", json!({ "slug": "guides" })).await;
    // The slug that a Vietnamese name derives keeps its letters, and the rule takes it.
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Ngôn ngữ lập trình", "ngôn-ngữ-lập-trình"))
        .acting_as_past_challenge(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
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
        .acting_as_past_challenge(&editor)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("name", "Another category already uses this name")]);

    // News › Releases and Events › Releases share a name.
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Releases", "news-releases").set(Category::parent_id, Some(news.id)))
        .acting_as_past_challenge(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    // A category keeps its own name.
    app.halogen()
        .tenant(&forge)
        .update::<CategoryResource>("news", section("News", "news"))
        .acting_as_past_challenge(&editor)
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
            .acting_as_past_challenge(&editor)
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
        .acting_as_past_challenge(&editor)
        .await;
    let page = edit.assert_halogen().resource::<CategoryResource>();
    assert_eq!(page.form_field(Category::parent_id)["component"], "TreeSelect");
    assert_eq!(
        page.form_field(Category::parent_id)["relationship"],
        json!({ "titleAttribute": "name", "preload": true, "ignoreRecord": true })
    );
    page.equals("recordModal.optionLabels", json!({}));
    let options = app
        .halogen()
        .tenant(&forge)
        .query([("record", "news")])
        .options::<CategoryResource>(Category::parent_id)
        .acting_as_past_challenge(&editor)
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
        .acting_as_past_challenge(&editor)
        .from(LIST)
        .await
        .assert_redirect_to(LIST);
    app.halogen()
        .tenant(&forge)
        .edit::<CategoryResource>("releases")
        .acting_as_past_challenge(&editor)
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
        .options::<CategoryResource>(Category::parent_id)
        .acting_as_past_challenge(&editor)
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
async fn a_category_nests_under_any_at_the_top_but_its_own_branch(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;
    let releases = create!(Category::factory() { name: "Releases", slug: "releases", parent_id: news.id })
        .recycle(&forge)
        .await?;
    let reviews = create!(Category::factory() { name: "Reviews", slug: "reviews" })
        .recycle(&forge)
        .await?;
    let save = async |slug: &str, name: &str, parent: Option<i64>| {
        app.halogen()
            .tenant(&forge)
            .update::<CategoryResource>(slug, section(name, slug).set(Category::parent_id, parent))
            .acting_as_past_challenge(&editor)
            .header("accept", "application/json")
            .await
    };

    // News has a section of its own, which under another would be a third level.
    for parent in [releases.id, reviews.id] {
        save("news", "News", Some(parent))
            .await
            .assert_unprocessable()
            .assert_invalid(&["parent_id"]);
    }
    save("reviews", "Reviews", Some(releases.id))
        .await
        .assert_unprocessable()
        .assert_invalid(&["parent_id"]);
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Betas", "betas").set(Category::parent_id, Some(releases.id)))
        .acting_as_past_challenge(&editor)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["parent_id"]);
    assert_eq!(Category::find_or_fail(news.id).await?.parent_id, None);

    for parent in [Some(news.id), None] {
        app.halogen()
            .tenant(&forge)
            .update::<CategoryResource>(
                "reviews",
                section("Reviews", "reviews").set(Category::parent_id, parent),
            )
            .acting_as_past_challenge(&editor)
            .from(LIST)
            .await
            .assert_redirect_to(LIST);
        assert_eq!(Category::find_or_fail(reviews.id).await?.parent_id, parent);
    }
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
                categories
                    .reads()
                    .route_key_of(&editor, &news.id.to_string())
                    .await?
                    .as_deref(),
                Some("news")
            );
            assert_eq!(categories.reads().route_key_of(&editor, "424242").await?, None);
            assert_eq!(categories.reads().route_key_of(&editor, "news").await?, None);
            Ok(())
        })
        .await?;
    // Outside a tenant, no section is reached.
    assert_eq!(
        categories.reads().route_key_of(&editor, &news.id.to_string()).await?,
        None
    );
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
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .equals("canCreate", false)
        .assert_can_see_table_records(["news"]);
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Guides", "guides"))
        .acting_as_past_challenge(&author)
        .from("/admin/forge/categories")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The editors keep the sections");
    app.halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_past_challenge(&contributor)
        .await
        .assert_forbidden();
    app.assert_database_missing("categories", json!({ "slug": "guides" }))
        .await;
    Ok(())
}

/// A section's View asks `CategoryPolicy::view`, which every role but a contributor passes, while its
/// edits stay the editors'.
#[laravel::test]
async fn the_policys_view_lets_every_reader_open_a_section(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .equals("can.news", ["view"]);
    app.halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("can.news", ["view", "update", "delete"]);
    Ok(())
}

#[laravel::test]
async fn one_query_draws_each_sections_posts_per_week(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let busy = create!(Category::factory() { slug: "busy" }).recycle(&forge).await?;
    for weeks in [0, 0, 2, 40] {
        let published_at = laravel::now().minus(weeks.weeks()).timestamp();
        create!(Post::factory().published() { category: &busy, published_at })
            .recycle(&forge)
            .await?;
    }
    let emptied = create!(Category::factory() { slug: "emptied" }).recycle(&forge).await?;
    create!(Post::factory().published() { category: &emptied, published_at: laravel::now().timestamp() })
        .recycle(&forge)
        .await?
        .delete()
        .await?;
    let trends = Queries::matching(|sql| sql.contains("from posts") && sql.contains("published_at >="));

    let page = app
        .halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_past_challenge(&staff(Role::Editor).await?)
        .await
        .assert_halogen();
    let drawn = |slug: &str| {
        let rows = page.prop("records.data").and_then(Value::as_array).expect("the rows");
        let row = rows.iter().find(|row| row["slug"] == slug).expect("the section");
        row["posts_trend_published_at"].clone()
    };
    assert_eq!(drawn("busy"), json!([0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 2]));
    assert_eq!(drawn("emptied"), json!(vec![0; 12]), "a post in the trash isn't drawn");
    assert_eq!(trends.count(), 1);
    Ok(())
}
