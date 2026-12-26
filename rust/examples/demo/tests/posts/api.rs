//! The posts through the newsroom's HTTP API: the weekly digest's list of the week's published posts
//! by section, the search-engine script's rewrite of a post's SEO title, which carries the post's
//! `ETag` so that it never overwrites an editor's save, and the writers' fees, which no script reads,
//! sorts, filters or sums, an admin's included.

use std::borrow::Cow;

use app::admin::resources::PostResource;
use app::models::{Category, Post, PostPolicy, Role, User};
use halogen::ai::Scope;
use halogen::api::ApiAccess;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::http::Method;
use laravel::model::create;
use laravel::testing::prelude::*;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Serialize;
use serde_json::json;

use crate::support::{draft, forge, staff};

/// A published post of The Forge's called `title`, filed under `category`, which paid its writer
/// `fee`.
async fn published(title: &str, category: &Category, fee: i64) -> laravel::Result<Post> {
    create!(Post::factory().published() { title: title, category_id: category.id, fee: fee })
        .recycle(&forge().await?)
        .await
}

/// The Forge's section called `name`.
async fn section(name: &str) -> laravel::Result<Category> {
    Category::create()
        .publication_id(forge().await?.id)
        .name(name)
        .slug(name.to_lowercase())
        .await
}

#[laravel::test]
async fn the_weekly_digest_lists_the_published_posts_by_section_without_their_fees(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let (news, reviews) = (section("News").await?, section("Reviews").await?);
    published("Rust 1.92 lands", &news, 2_000_000).await?;
    published("A week with Zed", &reviews, 3_000_000).await?;
    create!(Post::factory() { title: "Still a draft", fee: 1_000_000 })
        .recycle(&forge)
        .await?;

    let api = app.halogen().tenant(&forge).api(&admin);
    let query = "filter%5Bpublished%5D=true&sort=-published_at&group=category__name&summaries=true";
    let response = api.request(Method::GET, &format!("/posts?{query}")).await;
    response.assert_ok().assert_header("cache-control", "private, no-cache");
    let page = response.json();
    let titles: Vec<&str> = page["data"]
        .as_array()
        .expect("the page's posts")
        .iter()
        .filter_map(|post| post["title"].as_str())
        .collect();
    assert_eq!(titles.len(), 2, "{page}");
    assert!(!titles.contains(&"Still a draft"));
    // The framework's paginator, as it is, with the sections beside it.
    assert_eq!(page["current_page"], 1);
    assert_eq!(page["total"], 2);
    let first = page["first_page_url"].as_str().expect("the digest's first page");
    for parameter in query.split('&') {
        assert!(first.contains(parameter), "{first}");
    }
    let groups = page["groups"].as_array().expect("the page's sections");
    assert_eq!(groups.len(), 2, "{page}");
    // An admin budgets the fees in the panel, never through a script: there is nothing to sum.
    assert!(page["summaries"].is_null(), "{page}");
    assert!(!page.to_string().contains("fee"), "{page}");
    assert!(!page.to_string().contains("$title"), "{page}");
    Ok(())
}

#[laravel::test]
async fn a_script_can_t_sort_filter_or_group_posts_by_their_fees(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let api = app.halogen().tenant(&forge).api(&admin);

    for query in [
        "sort=fee",
        "filter%5Bfee%5D=100",
        "group=fee",
        "tab=archive",
        "lens=archive",
        "tab=drafts&lens=by-editors",
    ] {
        let response = api.request(Method::GET, &format!("/posts?{query}")).await;
        response.assert_problem_status(422);
        let problem = response.json();
        let errors = problem["errors"].as_array().expect("the problem's errors");
        // A query string's parameter has no JSON Pointer: the detail names it.
        assert!(
            errors.iter().all(|error| error.get("pointer").is_none()),
            "{query}: {problem}"
        );
    }
    let post = published("Rust 1.92 lands", &section("News").await?, 2_000_000).await?;
    let read = api.get::<PostResource>(post.id).await;
    read.assert_ok();
    assert!(read.json()["fee"].is_null() && read.json()["title"] == "Rust 1.92 lands");
    Ok(())
}

#[laravel::test]
async fn a_post_answers_its_version_as_its_etag_and_304_while_it_holds(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = published("Rust 1.92 lands", &section("News").await?, 0).await?;
    let api = app.halogen().tenant(&forge).api(&editor);

    let read = api.get::<PostResource>(post.id).await;
    read.assert_ok();
    let etag = read.header("etag").expect("the post's ETag").to_owned();
    assert!(etag.starts_with('"') && etag.ends_with('"'), "a strong tag: {etag}");
    assert!(read.json().get("version").is_none(), "the version is the ETag");

    let again = api.get::<PostResource>(post.id).header("if-none-match", &etag).await;
    again.assert_status(304).assert_header("etag", &etag);
    assert!(again.text().is_empty());
    api.get::<PostResource>(post.id)
        .header("if-none-match", "\"another\"")
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn the_seo_script_rewrites_a_title_only_over_the_version_it_read(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = published("Rust 1.92 lands", &section("News").await?, 0).await?;
    let api = app
        .halogen()
        .tenant(&forge)
        .api(&editor)
        .scopes([Scope::Read, Scope::Write]);
    let etag = api
        .get::<PostResource>(post.id)
        .await
        .header("etag")
        .expect("the post's ETag")
        .to_owned();

    // Without the version it read, the write could overwrite a save that it never saw.
    api.patch::<PostResource>(post.id, json!({ "seo_title": "Rust 1.92: what changes" }))
        .await
        .assert_precondition_required();

    let saved = api
        .patch::<PostResource>(post.id, json!({ "seo_title": "Rust 1.92: what changes" }))
        .header("if-match", &etag)
        .await;
    saved.assert_ok();
    assert_eq!(saved.json()["seo_title"], "Rust 1.92: what changes");
    let current = saved.header("etag").expect("the new ETag").to_owned();
    assert_ne!(current, etag);
    assert_eq!(
        Post::find_or_fail(post.id).await?.seo_title.as_deref(),
        Some("Rust 1.92: what changes")
    );

    // A second run of the script still holds the old version: it reads the post again first.
    let stale = api
        .patch::<PostResource>(post.id, json!({ "seo_title": "Something else" }))
        .header("if-match", &etag)
        .await;
    stale.assert_precondition_failed().assert_header("etag", &current);
    assert_eq!(stale.json()["record"]["seo_title"], "Rust 1.92: what changes");
    assert!(stale.json()["record"].get("fee").is_none());
    assert_eq!(
        Post::find_or_fail(post.id).await?.seo_title.as_deref(),
        Some("Rust 1.92: what changes")
    );
    Ok(())
}

#[laravel::test]
async fn a_write_token_reads_no_post_through_its_write(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = published("Rust 1.92 lands", &section("News").await?, 0).await?;
    let api = app.halogen().tenant(&forge).api(&editor).scopes([Scope::Write]);
    let stale = api
        .patch::<PostResource>(post.id, json!({ "seo_title": "Rust 1.92" }))
        .header("if-match", "\"another\"")
        .await;
    stale.assert_status(412);
    assert!(stale.json().get("record").is_none(), "{}", stale.text());
    assert!(!stale.text().contains("Rust 1.92 lands"), "{}", stale.text());

    // The answer's `ETag` lets the script write again.
    let etag = stale.header("etag").expect("the post's ETag").to_owned();
    let saved = api
        .patch::<PostResource>(post.id, json!({ "seo_title": "Rust 1.92" }))
        .header("if-match", &etag)
        .await;
    saved.assert_successful();
    assert!(!saved.text().contains("Rust 1.92 lands"), "{}", saved.text());
    assert_eq!(
        Post::find_or_fail(post.id).await?.seo_title.as_deref(),
        Some("Rust 1.92")
    );
    Ok(())
}

#[laravel::test]
async fn an_invalid_title_and_a_fee_are_each_named_by_their_pointer(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = published("Rust 1.92 lands", &section("News").await?, 0).await?;
    let api = app
        .halogen()
        .tenant(&forge)
        .api(&editor)
        .scopes([Scope::Read, Scope::Write]);
    let etag = api
        .get::<PostResource>(post.id)
        .await
        .header("etag")
        .expect("the post's ETag")
        .to_owned();

    api.patch::<PostResource>(post.id, json!({ "seo_title": "x".repeat(256) }))
        .header("if-match", &etag)
        .await
        .assert_problem(422, "/seo_title");
    // The fee is no field of a script's write, whatever it sends.
    api.patch::<PostResource>(post.id, json!({ "fee": 1 }))
        .header("if-match", &etag)
        .await
        .assert_problem(422, "/fee");
    assert_eq!(Post::find_or_fail(post.id).await?.fee, Some(0));
    Ok(())
}

#[laravel::test]
async fn the_api_creates_and_deletes_no_post_and_a_read_token_writes_none(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = published("Rust 1.92 lands", &section("News").await?, 0).await?;
    let api = app.halogen().tenant(&forge).api(&editor).scopes(Scope::ALL);

    api.post::<PostResource>(json!({ "title": "From a script" }))
        .await
        .assert_problem_status(404);
    api.delete::<PostResource>(post.id)
        .header("if-match", "*")
        .await
        .assert_problem_status(404);
    api.request(Method::PUT, &format!("/posts/{}", post.id))
        .json(json!({}))
        .await
        .assert_problem_status(405)
        .assert_header("allow", "GET, HEAD, PATCH, DELETE");

    let reader = app.halogen().tenant(&forge).api(&editor);
    let refused = reader
        .patch::<PostResource>(post.id, json!({ "seo_title": "Nope" }))
        .header("if-match", "*")
        .await;
    refused.assert_problem_status(403);
    assert!(
        refused
            .header("www-authenticate")
            .is_some_and(|challenge| challenge.contains("insufficient_scope")),
        "{:?}",
        refused.header("www-authenticate")
    );
    assert_eq!(Post::find_or_fail(post.id).await?.seo_title, post.seo_title);
    Ok(())
}

/// The View page names a post's writer, and shows its reading time for an editor's posts alone.
#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "bylines")]
impl halogen::ResourceHooks for BylineResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((
            TextEntry::new(Post::title),
            TextEntry::relationship(Post::user, User::name),
            TextEntry::new(Post::reading_time).visible_with(|post: &Post| post.user.role == Role::Editor),
        ))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().representation::<Byline>()
    }
}

#[derive(Serialize)]
struct Byline {
    id: i64,
    reading_time: Option<i32>,
    // The whole record, whose relationships its JSON leaves out until they load.
    post: Post,
}

impl From<&Post> for Byline {
    fn from(post: &Post) -> Self {
        Self {
            id: post.id,
            reading_time: post.reading_time,
            post: post.clone(),
        }
    }
}

impl JsonSchema for Byline {
    fn schema_name() -> Cow<'static, str> {
        "Byline".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "object" })
    }
}

fn with_bylines() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<BylineResource>());
            providers.add(app::write::panel());
        })
        .create()
}

/// A moderator may not list the writers, so the closure has no answer for them. The host's type reads what it did before
/// the closure: a list's records without their writers.
#[laravel::test(app = with_bylines)]
async fn a_program_is_answered_whatever_relationship_a_visible_with_reads(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let mut posts = Vec::new();
    for writer in [&editor, &author] {
        let mut post = draft(writer, &format!("By {}", writer.name)).await?;
        post.update().reading_time(Some(4)).await?;
        posts.push(post);
    }
    let moderator = staff(Role::Moderator).await?;
    for (reader, shown) in [(&editor, vec![editor.id]), (&moderator, vec![])] {
        let api = app.halogen().tenant(&forge).api(reader);
        for post in &posts {
            let read = api.get::<BylineResource>(post.id).await;
            read.assert_ok();
            let is_timed = read.json().get("reading_time").is_some();
            assert_eq!(
                is_timed,
                shown.contains(&post.user_id),
                "what {:?} reads of {}",
                reader.role,
                read.json()
            );
        }
        let listed = api.request(Method::GET, "/bylines").await;
        listed.assert_ok();
        let page = listed.json();
        let bylines = page["data"].as_array().expect("the page's bylines");
        assert_eq!(bylines.len(), 2, "{page}");
        let timed: Vec<i64> = bylines
            .iter()
            .filter(|byline| byline.get("reading_time").is_some())
            .filter_map(|byline| byline["post"]["user_id"].as_i64())
            .collect();
        assert_eq!(timed, shown, "what {:?} reads of {page}", reader.role);
        assert!(
            bylines.iter().all(|byline| byline["post"].get("user").is_none()),
            "{page}"
        );
    }
    Ok(())
}
