//! The plugin's own tests, on Halogen's plugin harness: it conforms to the panel's contract, its
//! banner's props among it, and in an application of its own, with a resource of posts as a host's,
//! it keeps a renamed post's old link, lists in the banner of a post's edit page that post's own old
//! links, forgets a deleted post's, lets the users who keep the links manage them, lists the
//! redirects that lead nowhere, reads its section from the environment and refuses a post path that
//! ends nowhere. They run on SQLite, or on the PostgreSQL, MySQL or MariaDB database that
//! `DATABASE_URL` names.

use std::collections::HashMap;

use halogen::action::{Actions, DeleteAction, EditAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{assert_plugin_conforms_in, plugin_app};
use halogen::{Admin, AnyPanel, Panel, Plugin, any_user};
use halogen_react::React;
use halogen_redirects::{
    PostLinks, Redirect, RedirectResource, RedirectStatus, Redirects, RedirectsConfig, RedirectsUser,
};
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::model::{create, model};
use laravel::str::Str;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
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
    /// Keeps the links.
    Editor,
    /// Reads them.
    Viewer,
    /// Has no need of them.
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
    fn can_keep_links(&self) -> bool {
        self.role == Role::Editor
    }

    fn can_read_links(&self) -> bool {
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
#[model]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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

/// The host's resource of its posts, whose renames the plugin follows. It is generic over the user,
/// as the plugin's own resources are: a resource of one user type needs a user model, which
/// `Staff` isn't.
#[halogen::resource(model = Post, policy = PostPolicy)]
impl<U: RedirectsUser> halogen::ResourceHooks for PostResource<U> {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DeleteAction>()
    }
}

impl<U: RedirectsUser> PostLinks for PostResource<U> {
    const TITLE_FIELD: &'static str = "title";

    async fn link_ending(_id: i64, title: &str) -> laravel::Result<String> {
        Ok(title.slug())
    }

    async fn link_endings() -> laravel::Result<Vec<String>> {
        Post::query().pluck(Post::slug).await
    }

    async fn titles(ids: Vec<i64>) -> laravel::Result<HashMap<i64, String>> {
        let posts = Post::query().filter(Post::id.is_in(ids)).get().await?;
        Ok(posts.into_iter().map(|post| (post.id, post.title)).collect())
    }
}

/// The posts' resource of the tests' panel.
type Posts = PostResource<Staff>;

/// The panel of the tests' application: the host's posts, and the plugin.
fn panel() -> Panel<Staff> {
    Panel::new(any_user::<Staff>)
        .renderer::<React>()
        .resource::<Posts>()
        .plugin::<Redirects<Posts>>()
}

fn configure() -> ApplicationBuilder {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel())
        .with_migrations(fixture_migrations())
        .with_env("REDIRECTS_POST_PATH", "/posts/");
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
}

fn create() -> Application {
    configure().create()
}

fn with_post_path() -> Application {
    configure().with_env("REDIRECTS_POST_PATH", "/articles/").create()
}

#[test]
fn the_plugin_conforms_beside_the_hosts_posts() {
    assert_plugin_conforms_in::<Redirects<Posts>, React, Staff, Admin>(
        Panel::new(any_user::<Staff>)
            .resource::<Posts>()
            .plugin::<Redirects<Posts>>(),
    );
}

#[laravel::test(app = create)]
async fn a_renamed_post_keeps_its_old_link(app: Application) -> laravel::Result<()> {
    let post = create!(Post {
        title: "Rust in 2026",
        slug: "rust-in-2026"
    })
    .await?;

    app.halogen::<Staff>()
        .update::<Posts>(post.id, FormData::new().set(Post::title, "Rust in 2027"))
        .acting_as(&writer())
        .await;

    app.assert_database_has(
        "redirects",
        json!({
            "post_id": post.id,
            "from_path": "/posts/rust-in-2026",
            "to_path": "/posts/rust-in-2027",
            "status": "moved_permanently",
        }),
    )
    .await;
    Ok(())
}

#[laravel::test(app = create)]
async fn the_banner_of_a_posts_edit_page_lists_its_own_old_links(app: Application) -> laravel::Result<()> {
    let renamed = create!(Post {
        title: "Rust in 2026",
        slug: "rust-in-2026"
    })
    .await?;
    let other = create!(Post {
        title: "Go in 2026",
        slug: "go-in-2026"
    })
    .await?;
    for (post, title) in [(&renamed, "Rust in 2027"), (&other, "Go in 2027")] {
        app.halogen::<Staff>()
            .update::<Posts>(post.id, FormData::new().set(Post::title, title))
            .acting_as(&writer())
            .await;
    }

    let edit = app
        .halogen::<Staff>()
        .edit::<Posts>(renamed.id)
        .acting_as(&writer())
        .await
        .assert_halogen();
    let hooks = edit.prop("panel.renderHooks").cloned().unwrap_or_default();
    let banner = hooks
        .as_array()
        .into_iter()
        .flatten()
        .find(|hook| hook["component"] == "RedirectsNotice")
        .expect("the writer gets the banner");
    let key = banner["propsKey"].as_str().expect("its props' key").to_owned();
    edit.reload_only(&["renderHookProps"]).await.equals(
        &format!("renderHookProps.{key}"),
        json!({
            "postPath": "/posts/",
            "oldLinks": ["/posts/rust-in-2026"],
            "kept": "Renamed posts keep their old :path links.",
            "oldLinksLead": "This post's old links lead here: :links.",
        }),
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_deleted_posts_old_links_are_forgotten_and_an_editors_stay(app: Application) -> laravel::Result<()> {
    let post = create!(Post {
        title: "First take",
        slug: "first-take"
    })
    .await?;
    app.halogen::<Staff>()
        .update::<Posts>(post.id, FormData::new().set(Post::title, "Second take"))
        .acting_as(&writer())
        .await;
    create!(Redirect {
        post_id: None,
        from_path: "/take",
        to_path: "/posts/second-take",
        status: RedirectStatus::MovedPermanently,
    })
    .await?;

    app.halogen::<Staff>()
        .call_action::<Posts, DeleteAction>(post.id, ())
        .acting_as(&writer())
        .await;

    app.assert_database_missing("redirects", json!({ "post_id": post.id }))
        .await;
    app.assert_database_has("redirects", json!({ "from_path": "/take", "post_id": null }))
        .await;
    Ok(())
}

#[laravel::test(app = create)]
async fn the_users_who_keep_the_links_manage_them_and_readers_read_them(app: Application) -> laravel::Result<()> {
    let old_feed = create!(Redirect::factory() { from_path: "/rss", to_path: "/feed" }).await?;

    for user in [editor(), viewer()] {
        app.halogen::<Staff>()
            .index::<RedirectResource<Staff>>()
            .acting_as(&user)
            .await
            .assert_halogen()
            .resource::<RedirectResource<Staff>>()
            .assert_can_see_table_records([old_feed.id]);
    }
    app.halogen::<Staff>()
        .index::<RedirectResource<Staff>>()
        .acting_as(&writer())
        .await
        .assert_forbidden();

    app.halogen::<Staff>()
        .store::<RedirectResource<Staff>>(
            FormData::new()
                .set(Redirect::from_path, "https://theforge.example/about-us/?ref=footer")
                .set(Redirect::to_path, "/about")
                .set(Redirect::status, RedirectStatus::PermanentRedirect),
        )
        .acting_as(&editor())
        .await;
    app.assert_database_has(
        "redirects",
        json!({ "from_path": "/about-us", "to_path": "/about", "status": "permanent_redirect" }),
    )
    .await;
    app.halogen::<Staff>()
        .store::<RedirectResource<Staff>>(
            FormData::new()
                .set(Redirect::from_path, "/sponsors")
                .set(Redirect::to_path, "/about"),
        )
        .acting_as(&viewer())
        .await;
    app.assert_database_missing("redirects", json!({ "from_path": "/sponsors" }))
        .await;
    Ok(())
}

#[laravel::test(app = create)]
async fn the_list_names_the_post_that_kept_each_link(app: Application) -> laravel::Result<()> {
    let post = create!(Post {
        title: "Rust in 2026",
        slug: "rust-in-2026"
    })
    .await?;
    app.halogen::<Staff>()
        .update::<Posts>(post.id, FormData::new().set(Post::title, "Rust in 2027"))
        .acting_as(&writer())
        .await;
    create!(Redirect::factory() { from_path: "/rss", to_path: "/feed" }).await?;

    let list = app
        .halogen::<Staff>()
        .index::<RedirectResource<Staff>>()
        .acting_as(&viewer())
        .await
        .assert_halogen();
    let rows = list
        .prop("records.data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let post_of = |link: &str| {
        let row = rows.iter().find(|row| row["from_path"] == link);
        row.expect("the link is in the list")["post"].clone()
    };
    assert_eq!(post_of("/posts/rust-in-2026"), "Rust in 2027");
    assert_eq!(post_of("/rss"), Value::Null);
    let columns = list
        .prop("resource.table.columns")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let column = columns.last().expect("the list has columns");
    assert_eq!(
        (&column["name"], &column["placeholder"]),
        (&json!("post"), &json!("Added by an editor"))
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn the_editors_download_the_redirects_that_lead_nowhere(app: Application) -> laravel::Result<()> {
    create!(Post {
        title: "Live",
        slug: "live"
    })
    .await?;
    create!(Redirect::factory() { from_path: "/posts/alive", to_path: "/posts/live" }).await?;
    create!(Redirect::factory() { from_path: "/posts/rust-weekly", to_path: "/posts/rust-in-2027" }).await?;

    app.get("/admin/redirects/broken-links")
        .acting_as(&viewer())
        .await
        .assert_forbidden();
    let download = app.get("/admin/redirects/broken-links").acting_as(&editor()).await;
    download.assert_ok();
    assert_eq!(download.header("content-type"), Some("text/csv; charset=utf-8"));
    assert_eq!(
        download.text(),
        "from_path,to_path\n/posts/rust-weekly,/posts/rust-in-2027\n"
    );
    Ok(())
}

#[laravel::test(app = with_post_path)]
async fn the_section_reads_the_environment(_app: Application) -> laravel::Result<()> {
    let config = laravel::config();
    let section = config.section::<RedirectsConfig>();
    assert_eq!(section.post_path, "/articles/");
    assert_eq!(section.search_console_property, "https://theforge.example/");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_post_path_that_the_website_cant_serve_stops_the_boot(_app: Application) {
    let panel = panel();
    let panel: &AnyPanel<Staff> = &panel;
    let boot = |post_path: &str| {
        let config = RedirectsConfig {
            post_path: post_path.to_owned(),
            search_console_property: String::new(),
        };
        async move { <Redirects<Posts> as Plugin<Staff>>::boot(&Redirects::default(), panel, &config).await }
    };

    let error = boot("/posts").await.expect_err("a path that ends nowhere");
    assert!(error.to_string().contains("REDIRECTS_POST_PATH `/posts`"), "{error}");
    let error = boot("/admin/posts/").await.expect_err("a path under the panel's");
    assert!(
        error
            .to_string()
            .contains("REDIRECTS_POST_PATH `/admin/posts/` is under the panel's path `/admin`"),
        "{error}"
    );
    boot("/posts/").await.expect("a path that ends before the slug boots");
}
