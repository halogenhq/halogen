//! Helpers that every area crate includes with `mod support;`. Each crate uses some of them, so the
//! others are dead code there.
#![allow(dead_code)]

pub mod spans;

use std::fmt::Display;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{Comment, CommentStatus, Post, Publication, Role, User};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use halogen::testing::FormData;
use laravel::Application;
use laravel::model::create;
use laravel::testing::TestResponse;
use serde_json::{Value, json};

/// The Forge, the title whose pages the tests visit, under `/admin/forge`, and whose records they make:
/// `app.halogen().tenant(&forge)` sends a test's requests under it, and a factory's `recycle(&forge)` files
/// the posts, the sections, the tags, the issues and the readers it makes under it.
pub async fn forge() -> laravel::Result<Publication> {
    title("The Forge", "forge").await
}

/// The Anvil, The Forge's sister title, whose records a request under The Forge never reaches.
pub async fn anvil() -> laravel::Result<Publication> {
    title("The Anvil", "anvil").await
}

async fn title(name: &str, slug: &str) -> laravel::Result<Publication> {
    Publication::first_or_create(
        Publication::slug.eq(slug),
        create!(Publication { name: name, slug: slug }),
    )
    .await
}

/// A verified staff member with `role`, who works for The Forge.
pub async fn staff(role: Role) -> laravel::Result<User> {
    User::factory()
        .role(role)
        .has(User::publications, &forge().await?)
        .create()
        .await
}

/// One staff member per role, for the tests that walk the role matrix.
pub struct Masthead {
    pub admin: User,
    pub editor: User,
    pub author: User,
    pub contributor: User,
    pub moderator: User,
    pub viewer: User,
}

impl Masthead {
    pub async fn hire() -> laravel::Result<Self> {
        Ok(Self {
            admin: staff(Role::Admin).await?,
            editor: staff(Role::Editor).await?,
            author: staff(Role::Author).await?,
            contributor: staff(Role::Contributor).await?,
            moderator: staff(Role::Moderator).await?,
            viewer: staff(Role::Viewer).await?,
        })
    }

    /// Each member with their role, in the role's order.
    pub fn members(&self) -> [(Role, &User); 6] {
        [
            (Role::Admin, &self.admin),
            (Role::Editor, &self.editor),
            (Role::Author, &self.author),
            (Role::Contributor, &self.contributor),
            (Role::Moderator, &self.moderator),
            (Role::Viewer, &self.viewer),
        ]
    }
}

/// A draft of The Forge's that `writer` owns.
pub async fn draft(writer: &User, title: &str) -> laravel::Result<Post> {
    create!(Post::factory() { user: writer, title: title })
        .recycle(&forge().await?)
        .await
}

/// A comment awaiting moderation on `post`.
pub async fn pending_comment(post: &Post) -> laravel::Result<Comment> {
    create!(Comment::factory() { post: post, status: CommentStatus::Pending }).await
}

/// The nonce of the response's `Content-Security-Policy`, after checking that its scripts run only
/// with it and what they load.
pub fn script_nonce(response: &TestResponse) -> String {
    let policy = response
        .header("content-security-policy")
        .expect("a Content-Security-Policy");
    let scripts = policy
        .split("; ")
        .find_map(|directive| directive.strip_prefix("script-src "))
        .expect("a script-src");
    let nonce = scripts
        .strip_prefix("'nonce-")
        .and_then(|rest| rest.strip_suffix("' 'strict-dynamic'"))
        .unwrap_or_else(|| panic!("scripts run only with the nonce: {policy}"));
    assert!(!policy.contains("unsafe-eval"), "{policy}");
    nonce.to_owned()
}

/// The post form's input for a new post by `writer`, which the form requires.
pub fn new_post(writer: &User, title: &str) -> FormData<Post> {
    FormData::new().set(Post::user_id, writer.id).set(Post::title, title)
}

/// The queries that match, counted from when the count starts.
pub struct Queries(Arc<AtomicUsize>);

impl Queries {
    /// Counts the queries from now on whose SQL `matches` accepts. It reads the SQL in lowercase with
    /// its identifiers unquoted, as `select count(*) from posts`, so that one matcher fits Postgres's
    /// double quotes and the backquotes of MySQL, MariaDB and SQLite.
    pub fn matching(matches: impl Fn(&str) -> bool + Send + Sync + 'static) -> Self {
        let counts = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&counts);
        laravel::db::listen(move |query| {
            if matches(&query.sql.to_lowercase().replace(['"', '`'], "")) {
                seen.fetch_add(1, Ordering::SeqCst);
            }
        });
        Self(counts)
    }

    pub fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

/// Whether `sql` names `identifier` as a whole word, as a table or a column.
pub fn names(sql: &str, identifier: &str) -> bool {
    sql.split(|character: char| !character.is_alphanumeric() && character != '_')
        .any(|word| word == identifier)
}

/// Fails the bell's store from now on, as a release that dropped the notifications table would:
/// each of its queries fails.
pub async fn fail_notifications_store() -> laravel::Result<()> {
    laravel::db::default_connection()?.schema().drop("notifications").await
}

/// The post form's input for an edit of `post`, which carries the values the form requires:
/// the title is required, and so are the excerpt of a ready post and the rights to a cover.
pub fn edit_of(post: &Post) -> FormData<Post> {
    FormData::new()
        .set(Post::title, post.title.as_str())
        .set(Post::excerpt, post.excerpt.clone())
        .set(Post::cover_licensed, post.cover_licensed)
}

/// The entity tag of `version`, the version of the record whose route key is `key`, as the panel's pages hold it.
pub fn version_tag(key: impl Display, version: impl Into<Value>) -> String {
    let named = json!([key.to_string(), version.into()]).to_string();
    format!("\"{}\"", URL_SAFE_NO_PAD.encode(named))
}

/// The names of the fields that a JSON response's errors name, in order.
#[track_caller]
pub fn error_names(response: &TestResponse) -> Vec<String> {
    response.assert_status(422);
    let errors = response.json()["errors"].clone();
    errors.as_object().expect("the errors").keys().cloned().collect()
}

pub const REVERB: [(&str, &str); 7] = [
    ("BROADCAST_CONNECTION", "reverb"),
    ("REVERB_APP_ID", "forge"),
    ("REVERB_APP_KEY", "forge-key"),
    ("REVERB_APP_SECRET", "forge-secret"),
    ("REVERB_HOST", "ws.theforge.test"),
    ("REVERB_PORT", "443"),
    ("REVERB_SCHEME", "https"),
];

/// The application as it runs with Reverb.
pub fn with_reverb() -> Application {
    app::testing::configure().with_envs(REVERB).create()
}
