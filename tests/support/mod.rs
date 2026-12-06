//! Helpers that every area crate includes with `mod support;`. Each crate uses some of them, so the
//! others are dead code there.
#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{Comment, CommentStatus, Post, Role, User};
use halogen::testing::FormData;
use laravel::model::create;

/// A verified staff member with `role`.
pub async fn staff(role: Role) -> laravel::Result<User> {
    User::factory().role(role).create().await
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

/// A draft that `writer` owns.
pub async fn draft(writer: &User, title: &str) -> laravel::Result<Post> {
    create!(Post::factory() { user: writer, title: title }).await
}

/// A comment awaiting moderation on `post`.
pub async fn pending_comment(post: &Post) -> laravel::Result<Comment> {
    create!(Comment::factory() { post: post, status: CommentStatus::Pending }).await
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
