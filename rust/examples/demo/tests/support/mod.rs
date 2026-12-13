//! Helpers that every area crate includes with `mod support;`. Each crate uses some of them, so the
//! others are dead code there.
#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{Comment, CommentStatus, Post, Publication, Role, User};
use halogen::testing::{FormData, PassesMultiFactorChallenges, TestFormAction, TestFormState, app_authentication_code};
use laravel::Application;
use laravel::model::create;
use laravel::testing::{MakesHttpRequests, TestRequest, TestResponse};
use serde_json::json;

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

/// Sends a panel request as a staff member who logged in through the panel: the framework's
/// `acting_as`, with a session that passed their multi-factor challenge, as the panel's login leaves
/// it. The factory's staff have their authenticator app set up, which the panel asks for otherwise.
pub trait ActingAsStaff {
    fn acting_as_staff(self, member: &User) -> Self;
}

impl ActingAsStaff for TestRequest {
    fn acting_as_staff(self, member: &User) -> Self {
        self.acting_as(member).with_multi_factor_challenge_passed(member)
    }
}

impl<M> ActingAsStaff for TestFormAction<M> {
    fn acting_as_staff(self, member: &User) -> Self {
        self.acting_as(member).with_multi_factor_challenge_passed(member)
    }
}

impl<M> ActingAsStaff for TestFormState<M> {
    fn acting_as_staff(self, member: &User) -> Self {
        self.acting_as(member).with_multi_factor_challenge_passed(member)
    }
}

/// The panel's multi-factor challenge, where its login leads a staff member with a second factor.
pub const CHALLENGE: &str = "/admin/multi-factor-authentication/challenge";

/// Answers the challenge that `login`, the password step's answer, leads to, with the code that
/// `member`'s authenticator app shows now, as the browser does. The answer's cookies hold the
/// logged-in session.
pub async fn pass_challenge(app: &Application, login: &TestResponse, member: &User) -> TestResponse {
    login.assert_redirect_to(CHALLENGE);
    app.post(CHALLENGE)
        .with_cookies_from(login)
        .json(json!({ "provider": "app", "code": app_authentication_code(member) }))
        .await
}

/// `member`'s session, logged in through the panel's login and challenge as the browser does: the
/// requests that send its cookies share it, and the panel loads its user as it loads a browser's.
pub async fn log_in(app: &Application, member: &User) -> TestResponse {
    let login = app
        .post("/admin/login")
        .json(json!({ "email": member.email, "password": "password" }))
        .await;
    pass_challenge(app, &login, member).await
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
