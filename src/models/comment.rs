use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Post, User};

/// Where a comment is in the moderation queue.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum CommentStatus {
    /// Waiting for a moderator; the website doesn't show it yet.
    Pending,
    Approved,
    Spam,
}

/// A reader's comment on a post, written on the website and moderated in the panel.
#[model]
pub struct Comment {
    pub id: i64,
    pub post_id: i64,
    pub author_name: String,
    pub author_email: String,
    /// Markdown, with code blocks, as the reader wrote it.
    pub body: String,
    #[default]
    pub status: CommentStatus,
    /// Where the website received the comment from, which moderators read to spot spam.
    pub ip_address: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Post>,
}

halogen::columns!(Comment);

/// Moderators, editors and admins run the queue; the others read it.
pub struct CommentPolicy;

#[policy]
impl CommentPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        moderates(user)
    }

    pub fn update(user: &User, _comment: &Comment) -> Access {
        moderates(user)
    }

    pub fn delete(user: &User, _comment: &Comment) -> Access {
        moderates(user)
    }

    /// Approves a comment or marks it as spam.
    pub fn moderate(user: &User, _comment: &Comment) -> Access {
        moderates(user)
    }
}

fn moderates(user: &User) -> Access {
    match user.role.can_moderate() {
        true => Access::allow(),
        false => Access::deny("Only moderators and editors moderate comments."),
    }
}

#[factory(Comment)]
pub struct CommentFactory;

/// A pending comment on a new post.
impl CommentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Comment> {
        create!(Comment {
            post: Post::factory(),
            author_name: fake.name(),
            author_email: fake.email(),
            body: fake.paragraph(),
            ip_address: fake.ipv4(),
        })
    }

    pub fn status(self, status: CommentStatus) -> Self {
        self.state(move |comment, _| comment.status(status))
    }
}
