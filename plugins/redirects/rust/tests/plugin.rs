//! The Redirects plugin conforms to the panel's plugin contract, and in an application of its own it keeps the old
//! address of each renamed post, answers what the website has no page at, for one address or a whole section, refuses a
//! redirect that leads back to itself or to a stranger's website, and lists the addresses that visitors missed. The
//! tests run on SQLite, or on the database that `DATABASE_URL` names.

use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::form::{Form, TextInput};
use halogen::i18n::Label;
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{assert_plugin_conforms, plugin_app};
use halogen::{AnyPanel, Cluster, HasTenants, Panel, Plugin, Status, Tenant, any_user};
use halogen_react::React;
use halogen_redirects::{
    AddRedirect, AddRedirectInput, AddRedirects, CheckLink, CheckLinkInput, CheckUser, HasLink, IgnorePage,
    MissingPage, MissingPageResource, Redirect, RedirectResource, RedirectStatus, Redirects, RedirectsUser,
    ShowPageAgain,
};
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::{self, values};
use laravel::hash::PasswordHash;
use laravel::model::{Column, create, model, update};
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;
use serde_json::{Value, json};

laravel::db::migrations!(fn fixture_migrations = "tests/migrations");

/// A user of the tests' website, in the part that `role` plays.
#[derive(Clone, Debug, Serialize)]
struct Staff {
    id: i64,
    name: &'static str,
    #[serde(skip)]
    role: Role,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    /// Manages the redirects.
    Editor,
    /// Sees them.
    Viewer,
    /// Has nothing to do with them.
    Writer,
}

impl Authenticatable for Staff {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl RedirectsUser for Staff {
    fn can_manage_redirects(&self) -> bool {
        self.role == Role::Editor
    }

    fn can_view_redirects(&self) -> bool {
        self.role != Role::Writer
    }
}

fn editor() -> Staff {
    Staff {
        id: 1,
        name: "Edith",
        role: Role::Editor,
    }
}

fn viewer() -> Staff {
    Staff {
        id: 2,
        name: "Victor",
        role: Role::Viewer,
    }
}

fn writer() -> Staff {
    Staff {
        id: 3,
        name: "Wren",
        role: Role::Writer,
    }
}

/// A post of the tests' website, as a host's.
#[model(morph = "post")]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl HasLink for Post {
    const COLUMN: Column<Self, String> = Self::slug;

    async fn link(&self, slug: &str) -> laravel::Result<Option<String>> {
        Ok(match slug.split('-').next() {
            Some("draft") => None,
            // As a route's own URL may be.
            Some("full") => Some(format!("https://website.example/posts/{slug}/")),
            _ => Some(format!("/posts/{slug}")),
        })
    }
}

/// Every user writes the posts.
pub struct PostPolicy;

impl PostPolicy {
    pub fn view_any<U: RedirectsUser>(_user: &U) -> bool {
        true
    }

    pub fn create<U: RedirectsUser>(_user: &U) -> bool {
        true
    }

    pub fn update<U: RedirectsUser>(_user: &U, _post: &Post) -> bool {
        true
    }

    pub fn delete<U: RedirectsUser>(_user: &U, _post: &Post) -> bool {
        true
    }
}

/// The host's resource of its posts, whose titles the list shows. It is generic over the user, as the plugin's own
/// resources are: a resource of one user type needs a user model, which `Staff` isn't.
#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl<U: RedirectsUser> halogen::ResourceHooks for PostResource<U> {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required(),
            TextInput::new(Post::slug).required(),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns([TextColumn::new(Post::title)])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DeleteAction>()
    }
}

struct Website;

impl Cluster for Website {
    const SLUG: &'static str = "website";

    fn title() -> Label {
        "Website".into()
    }
}

type RedirectList = RedirectResource<Staff>;
type MissingPages = MissingPageResource<Staff>;

fn application(plugin: Redirects) -> Application {
    let panel = Panel::new(any_user::<Staff>)
        .renderer::<React>()
        .resource::<PostResource<Staff>>()
        .plugin_with(plugin);
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_migrations(fixture_migrations());
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

fn create() -> Application {
    application(
        Redirects::default()
            .owner::<Post>()
            .external_origins(["https://shop.example"])
            .missing_pages(),
    )
}

fn by_default() -> Application {
    application(Redirects::default())
}

async fn post(slug: &str) -> laravel::Result<Post> {
    create!(Post { title: "A post", slug }).await
}

async fn rename(post: &mut Post, slug: &str) -> laravel::Result<()> {
    update!(post { slug }).await
}

async fn redirect(from: &str, to: &str) -> laravel::Result<Redirect> {
    create!(Redirect {
        from_path: from,
        to_path: to
    })
    .await
}

/// The old addresses and where each leads, oldest first.
async fn redirects() -> laravel::Result<Vec<(String, String)>> {
    let redirects = Redirect::query().order_by(Redirect::id.asc()).get().await?;
    Ok(redirects
        .into_iter()
        .map(|redirect| (redirect.from_path, redirect.to_path))
        .collect())
}

fn leads(from: &str, to: &str) -> (String, String) {
    (from.to_owned(), to.to_owned())
}

#[test]
fn the_plugin_conforms_to_the_panels_contract() {
    assert_plugin_conforms::<Staff, React>(Redirects::default());
    assert_plugin_conforms::<Staff, React>(
        Redirects::default()
            .owner::<Post>()
            .missing_pages()
            .ignored_paths(["/feed/*"])
            .cluster::<Website>(),
    );
    // What the plugin directory's check of a release boots.
    assert_plugin_conforms::<CheckUser, React>(Redirects::default());
}

#[laravel::test(app = create)]
async fn every_old_address_leads_straight_to_the_latest(app: Application) -> laravel::Result<()> {
    let mut post = post("first").await?;
    rename(&mut post, "second").await?;
    rename(&mut post, "third").await?;
    assert_eq!(
        redirects().await?,
        [
            leads("/posts/first", "/posts/third"),
            leads("/posts/second", "/posts/third")
        ]
    );
    app.assert_database_has(
        "halogen_redirects",
        json!({ "owner_type": "post", "owner_id": post.id.to_string(), "status": "permanent" }),
    )
    .await;

    // Its first address is its page again.
    rename(&mut post, "first").await?;
    assert_eq!(
        redirects().await?,
        [
            leads("/posts/second", "/posts/first"),
            leads("/posts/third", "/posts/first")
        ]
    );
    assert_eq!(Redirect::of(&post).await?.len(), 2);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_whole_url_of_a_page_counts_from_its_path_on(_app: Application) -> laravel::Result<()> {
    let mut post = post("full-first").await?;
    rename(&mut post, "full-second").await?;
    rename(&mut post, "full-third").await?;
    assert_eq!(
        redirects().await?,
        [
            leads("/posts/full-first", "/posts/full-third/"),
            leads("/posts/full-second", "/posts/full-third/")
        ]
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_that_keeps_the_address_and_a_draft_keep_nothing(_app: Application) -> laravel::Result<()> {
    let mut kept = post("kept").await?;
    update!(kept { title: "Another title" }).await?;
    let mut draft = post("draft-one").await?;
    rename(&mut draft, "published").await?;
    assert!(redirects().await?.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_redirect_that_somebody_added_stays_through_a_rename(_app: Application) -> laravel::Result<()> {
    let mut post = post("sale").await?;
    redirect("/posts/sale", "/offers").await?;
    redirect("/promo", "/posts/sale").await?;
    rename(&mut post, "winter-sale").await?;
    assert_eq!(
        redirects().await?,
        [leads("/posts/sale", "/offers"), leads("/promo", "/posts/winter-sale")]
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_deleted_posts_old_addresses_are_forgotten(_app: Application) -> laravel::Result<()> {
    let mut post = post("first").await?;
    rename(&mut post, "second").await?;
    redirect("/promo", "/posts/second").await?;
    post.delete().await?;
    assert_eq!(redirects().await?, [leads("/promo", "/posts/second")]);
    Ok(())
}

#[laravel::test(app = create)]
async fn an_old_address_is_answered_and_counted(app: Application) -> laravel::Result<()> {
    let about = redirect("/about-us", "/about?tab=team#top").await?;
    let sale = create!(Redirect {
        from_path: "/bài cũ",
        to_path: "https://shop.example/sale",
        status: RedirectStatus::Temporary,
    })
    .await?;

    app.get("/about-us/?utm_source=mail")
        .await
        .assert_status(301)
        .assert_header("location", "/about?tab=team&utm_source=mail#top")
        .assert_header("cache-control", "no-cache");
    app.get("/b%C3%A0i%20c%C5%A9")
        .await
        .assert_status(302)
        .assert_header("location", "https://shop.example/sale");
    app.post("/about-us").await.assert_not_found();

    app.assert_database_has("halogen_redirects", json!({ "id": about.id, "hits": 1 }))
        .await;
    let counted = Redirect::find_or_fail(sale.id).await?;
    assert_eq!(counted.hits, 1);
    assert!(counted.last_hit_at.is_some());
    assert_eq!(counted.updated_at, sale.updated_at, "a visit is no edit");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_section_moves_with_what_is_under_it(app: Application) -> laravel::Result<()> {
    redirect("/blog/*", "/news/*").await?;
    redirect("/blog/2020/*", "/archive").await?;
    redirect("/blog/rust", "/rust").await?;
    for (path, location) in [
        ("/blog", "/news"),
        ("/blog/go/generics", "/news/go/generics"),
        ("/blog/2020/may", "/archive"),
        ("/blog/rust", "/rust"),
        ("/blog//evil.example", "/news/evil.example"),
    ] {
        app.get(path)
            .await
            .assert_status(301)
            .assert_header("location", location);
    }
    app.get("/blogger").await.assert_not_found();
    Ok(())
}

#[laravel::test(app = create)]
async fn a_section_may_lead_to_a_page_inside_itself(app: Application) -> laravel::Result<()> {
    for (from, to) in [("/blog/*", "/blog"), ("/events/*", "/events/archive")] {
        app.post("/admin/redirects")
            .json(json!({ "from_path": from, "to_path": to, "status": "permanent" }))
            .acting_as(&editor())
            .await;
    }
    assert_eq!(
        redirects().await?,
        [leads("/blog/*", "/blog"), leads("/events/*", "/events/archive")]
    );
    for (path, location) in [("/blog/2026/rust", "/blog"), ("/events/may", "/events/archive")] {
        app.get(path)
            .await
            .assert_status(301)
            .assert_header("location", location);
    }
    // The website has no page there, so nothing ends the circle.
    app.get("/blog").await.assert_not_found();
    Ok(())
}

#[laravel::test(app = create)]
async fn a_circle_and_the_panels_own_addresses_stay_missing(app: Application) -> laravel::Result<()> {
    redirect("/there", "/back").await?;
    redirect("/back", "/there").await?;
    redirect("/admin/old", "/about").await?;
    redirect("/elsewhere", "https://evil.example").await?;
    for path in ["/there", "/admin/old", "/elsewhere"] {
        // The panel sends a guest to its login, whatever the address.
        app.get(path).acting_as(&editor()).await.assert_not_found();
    }
    app.assert_database_missing("halogen_missing_pages", json!({ "path": "/admin/old" }))
        .await;
    Ok(())
}

#[laravel::test(app = create)]
async fn who_manages_the_redirects_writes_them_and_who_sees_them_reads_them(app: Application) -> laravel::Result<()> {
    let row = redirect("/rss", "/feed").await?;
    for user in [editor(), viewer()] {
        app.halogen::<Staff>()
            .index::<RedirectList>()
            .acting_as(&user)
            .await
            .assert_halogen()
            .resource::<RedirectList>()
            .assert_can_see_table_records([row.id]);
    }
    app.halogen::<Staff>()
        .index::<RedirectList>()
        .acting_as(&writer())
        .await
        .assert_forbidden();

    let sponsors = || {
        FormData::new()
            .set(Redirect::from_path, "https://website.example/sponsors/?ref=footer")
            .set(Redirect::to_path, "/partners")
            .set(Redirect::status, RedirectStatus::Temporary)
    };
    app.halogen::<Staff>()
        .store::<RedirectList>(sponsors())
        .acting_as(&viewer())
        .await;
    app.assert_database_missing("halogen_redirects", json!({ "from_path": "/sponsors" }))
        .await;
    app.halogen::<Staff>()
        .store::<RedirectList>(sponsors())
        .acting_as(&editor())
        .await;
    app.assert_database_has(
        "halogen_redirects",
        json!({ "from_path": "/sponsors", "to_path": "/partners", "status": "temporary", "owner_type": null }),
    )
    .await;
    Ok(())
}

#[laravel::test(app = create)]
async fn the_form_refuses_what_the_website_cant_answer_with(app: Application) -> laravel::Result<()> {
    redirect("/b", "/a").await?;
    for (from, to, field) in [
        ("/blog*", "/news", "from_path"),
        ("/*/blog", "/news", "from_path"),
        ("/b", "/news", "from_path"),
        ("/offer", "offer", "to_path"),
        ("/offer", "//evil.example", "to_path"),
        ("/offer", "https://evil.example", "to_path"),
        ("/offer", "https://shop.example.evil.example", "to_path"),
        ("/offer", "/offers/*", "to_path"),
        ("/offer", "/offer?again=1", "to_path"),
        ("/a", "/b", "to_path"),
        ("/blog/*", "/blog/news/*", "to_path"),
    ] {
        app.post("/admin/redirects")
            .json(json!({ "from_path": from, "to_path": to, "status": "permanent" }))
            .acting_as(&editor())
            .await
            .assert_status(422)
            .assert_invalid(&[field]);
    }
    assert_eq!(redirects().await?, [leads("/b", "/a")]);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_saved_redirect_shortens_those_that_lead_to_it(app: Application) -> laravel::Result<()> {
    redirect("/a", "/b").await?;
    app.halogen::<Staff>()
        .store::<RedirectList>(
            FormData::new()
                .set(Redirect::from_path, "/b")
                .set(Redirect::to_path, "/c")
                .set(Redirect::status, RedirectStatus::Permanent),
        )
        .acting_as(&editor())
        .await;
    assert_eq!(redirects().await?, [leads("/a", "/c"), leads("/b", "/c")]);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_list_names_the_record_that_kept_each_address(app: Application) -> laravel::Result<()> {
    let mut post = post("first").await?;
    rename(&mut post, "second").await?;
    redirect("/rss", "/feed").await?;

    let list = app
        .halogen::<Staff>()
        .index::<RedirectList>()
        .acting_as(&viewer())
        .await
        .assert_halogen();
    let rows = list
        .prop("records.data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let record_of = |address: &str| {
        let row = rows.iter().find(|row| row["from_path"] == address);
        row.expect("the address is in the list")["record"].clone()
    };
    assert_eq!(record_of("/posts/first"), "A post");
    assert_eq!(record_of("/rss"), Value::Null);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_pasted_link_says_where_it_leads(app: Application) -> laravel::Result<()> {
    redirect("/old", "/new").await?;
    for (link, status, title) in [
        (
            "https://website.example/old?utm_source=mail",
            Status::Success,
            "/old leads to /new, with a 301",
        ),
        ("/nowhere", Status::Info, "/nowhere has no redirect"),
    ] {
        app.halogen::<Staff>()
            .call_resource_action::<RedirectList, CheckLink>(CheckLinkInput { link: link.to_owned() })
            .acting_as(&viewer())
            .from("/admin/redirects")
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(status, title);
    }
    Ok(())
}

#[laravel::test(app = by_default)]
async fn the_missing_pages_are_off_by_default(app: Application) -> laravel::Result<()> {
    app.get("/nowhere").await.assert_not_found();
    app.assert_database_count("halogen_missing_pages", 0).await;
    app.get("/admin/missing-pages")
        .acting_as(&editor())
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test(app = create)]
async fn a_missing_page_is_kept_with_the_page_that_links_to_it(app: Application) -> laravel::Result<()> {
    app.get("/nowhere")
        .header("referer", "https://elsewhere.example/links?session=1")
        .await
        .assert_not_found();
    app.assert_database_has(
        "halogen_missing_pages",
        json!({
            "path": "/nowhere",
            "hits": 1,
            "linked_from": "https://elsewhere.example/links",
            "has_own_link": false,
        }),
    )
    .await;

    app.get("/nowhere?page=2")
        .header("referer", "http://localhost/about?tab=team")
        .await
        .assert_not_found();
    app.assert_database_has(
        "halogen_missing_pages",
        json!({ "path": "/nowhere", "hits": 2, "linked_from": "/about", "has_own_link": true }),
    )
    .await;

    for path in ["/wp-login.php", "/.env", "/api/posts", "/posts/*"] {
        app.get(path).await.assert_not_found();
    }
    app.assert_database_count("halogen_missing_pages", 1).await;
    Ok(())
}

#[laravel::test(app = create)]
async fn a_minute_keeps_ten_missing_pages(app: Application) -> laravel::Result<()> {
    for page in 0..12 {
        app.get(format!("/nowhere-{page}")).await.assert_not_found();
    }
    app.assert_database_count("halogen_missing_pages", 10).await;
    app.travel(61.seconds());
    app.get("/nowhere-12").await.assert_not_found();
    app.assert_database_count("halogen_missing_pages", 11).await;
    Ok(())
}

#[laravel::test(app = create)]
async fn a_full_table_loses_the_page_that_was_asked_for_least(app: Application) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let page = |path: String, hits: i64, is_linked: bool| {
        values! { path: path, hits: hits, has_own_link: is_linked, first_seen_at: now, last_seen_at: now }
    };
    let mut pages = vec![page("/linked".to_owned(), 1, true), page("/rare".to_owned(), 1, false)];
    pages.extend((3..=10_000).map(|number| page(format!("/wanted-{number}"), 2, false)));
    for some in pages.chunks(500) {
        db::table("halogen_missing_pages").insert(some.to_vec()).await?;
    }

    app.get("/nowhere").await.assert_not_found();
    app.assert_database_count("halogen_missing_pages", 10_000).await;
    app.assert_database_missing("halogen_missing_pages", json!({ "path": "/rare" }))
        .await;
    for path in ["/linked", "/nowhere"] {
        app.assert_database_has("halogen_missing_pages", json!({ "path": path }))
            .await;
    }

    db::table("halogen_missing_pages")
        .update(values! { ignored_at: now })
        .await?;
    app.get("/one-too-many").await.assert_not_found();
    app.assert_database_count("halogen_missing_pages", 10_000).await;
    app.assert_database_missing("halogen_missing_pages", json!({ "path": "/one-too-many" }))
        .await;
    Ok(())
}

#[laravel::test(app = create)]
async fn a_missing_page_is_answered_or_ignored(app: Application) -> laravel::Result<()> {
    let wanted = create!(MissingPage::factory() { path: "/wanted" }).await?;
    let scanned = create!(MissingPage::factory() { path: "/scanned" }).await?;
    let input = |to: &str| AddRedirectInput {
        to_path: to.to_owned(),
        status: RedirectStatus::Permanent,
    };

    app.halogen::<Staff>()
        .call_action::<MissingPages, AddRedirect<Staff>>(wanted.id, input("/wanted"))
        .acting_as(&editor())
        .await;
    app.halogen::<Staff>()
        .call_action::<MissingPages, AddRedirect<Staff>>(wanted.id, input("/found"))
        .acting_as(&viewer())
        .await;
    assert!(redirects().await?.is_empty());
    app.halogen::<Staff>()
        .call_action::<MissingPages, AddRedirect<Staff>>(wanted.id, input("/found"))
        .acting_as(&editor())
        .await;
    assert_eq!(redirects().await?, [leads("/wanted", "/found")]);
    app.assert_database_missing("halogen_missing_pages", json!({ "id": wanted.id }))
        .await;

    app.halogen::<Staff>()
        .call_action::<MissingPages, IgnorePage<Staff>>(scanned.id, ())
        .acting_as(&editor())
        .await;
    assert!(MissingPage::find_or_fail(scanned.id).await?.ignored_at.is_some());
    app.halogen::<Staff>()
        .call_action::<MissingPages, ShowPageAgain<Staff>>(scanned.id, ())
        .acting_as(&editor())
        .await;
    assert!(MissingPage::find_or_fail(scanned.id).await?.ignored_at.is_none());
    Ok(())
}

#[laravel::test(app = create)]
async fn the_selected_missing_pages_lead_to_one_address(app: Application) -> laravel::Result<()> {
    let first = create!(MissingPage::factory() { path: "/first" }).await?;
    let second = create!(MissingPage::factory() { path: "/second" }).await?;
    app.halogen::<Staff>()
        .call_bulk_action::<MissingPages, AddRedirects<Staff>>(
            [first.id, second.id],
            AddRedirectInput {
                to_path: "/found".to_owned(),
                status: RedirectStatus::Temporary,
            },
        )
        .acting_as(&editor())
        .await;
    let mut redirects = redirects().await?;
    redirects.sort();
    assert_eq!(redirects, [leads("/first", "/found"), leads("/second", "/found")]);
    app.assert_database_count("halogen_missing_pages", 0).await;
    Ok(())
}

#[laravel::test(app = create)]
async fn a_section_answers_the_missing_pages_under_it(app: Application) -> laravel::Result<()> {
    for path in ["/blog/rust", "/blog", "/blogger", "/Blog/rust"] {
        create!(MissingPage::factory() { path }).await?;
    }
    app.halogen::<Staff>()
        .store::<RedirectList>(
            FormData::new()
                .set(Redirect::from_path, "/blog/*")
                .set(Redirect::to_path, "/news")
                .set(Redirect::status, RedirectStatus::Permanent),
        )
        .acting_as(&editor())
        .await;
    let mut left = MissingPage::query().pluck(MissingPage::path).await?;
    left.sort();
    assert_eq!(left, ["/Blog/rust", "/blogger"]);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_prune_forgets_what_nobody_asked_for_in_a_month(app: Application) -> laravel::Result<()> {
    create!(MissingPage::factory() { path: "/stale" }).await?;
    create!(MissingPage::factory() { path: "/ignored", ignored_at: laravel::now() }).await?;
    app.travel(31.days());
    create!(MissingPage::factory() { path: "/fresh" }).await?;
    app.command("halogen:prune").await.assert_successful();
    let mut left = MissingPage::query().pluck(MissingPage::path).await?;
    left.sort();
    assert_eq!(left, ["/fresh", "/ignored"]);
    Ok(())
}

/// A publication of a panel's tenants, which would share the redirects.
#[model]
pub struct Publication {
    pub id: i64,
    pub name: String,
}

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl HasTenants<Publication> for Staff {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Ok(Vec::new())
    }

    async fn can_access_tenant(&self, _publication: &Publication) -> laravel::Result<bool> {
        Ok(false)
    }
}

#[laravel::test(app = by_default)]
async fn a_shared_list_another_website_and_other_settings_take_a_word(_app: Application) {
    let panel = Panel::new(any_user::<Staff>).tenant::<Publication>();
    let panel: &AnyPanel<Staff> = &panel;
    let boot = |plugin: Redirects| async move { <Redirects as Plugin<Staff>>::boot(&plugin, panel, &()).await };
    for (plugin, problem) in [
        (Redirects::default(), "`Redirects::default().across_tenants()`"),
        (
            Redirects::default().across_tenants().external_origins(["shop.example"]),
            "its `external_origins` names `shop.example`",
        ),
        (
            Redirects::default().across_tenants().missing_pages(),
            "another panel adds the plugin with other settings",
        ),
        (
            Redirects::default().across_tenants().owner::<Post>(),
            "another panel adds the plugin with other settings",
        ),
    ] {
        let error = boot(plugin).await.expect_err(problem);
        assert!(error.to_string().contains(problem), "{error}");
    }
    boot(Redirects::default().across_tenants())
        .await
        .expect("the panel starts");
}
