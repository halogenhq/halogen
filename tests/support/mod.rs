//! Helpers that every area crate includes with `mod support;`. Each crate uses some of them, so the
//! others are dead code there.
#![allow(dead_code)]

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
