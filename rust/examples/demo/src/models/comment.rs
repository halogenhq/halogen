use halogen::i18n::Catalog;
use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Post, Records, User};

/// Where a comment is in the moderation queue, whose badge on a post's comments reads in its color.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasColor,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum CommentStatus {
    /// Waiting for a moderator; the website doesn't show it yet.
    #[label(Records::CommentPending)]
    #[color(Warning)]
    Pending,
    #[label(Records::CommentApproved)]
    #[color(Success)]
    Approved,
    #[label(Records::CommentSpam)]
    #[color(Danger)]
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
    /// Counts the saves and the moderators' decisions, so that an edit opened before a colleague's
    /// decision is a conflict.
    #[default]
    pub lock_version: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// When a moderator deleted the comment, which keeps it in the trash until an admin deletes it for good.
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub post: BelongsTo<Post>,
}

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

    /// Puts a comment in the trash, out of the website and the queue.
    pub fn delete(user: &User, _comment: &Comment) -> Access {
        moderates(user)
    }

    /// Takes a comment out of the trash: an editor's call, when a moderator deleted a fair one.
    pub fn restore(user: &User, _comment: &Comment) -> bool {
        user.role.can_edit()
    }

    /// Deletes a comment for good, which only the admins do, for a reader who asks for it.
    pub fn force_delete(user: &User, _comment: &Comment) -> bool {
        user.is_admin()
    }

    /// Approves a comment or marks it as spam.
    pub fn moderate(user: &User, _comment: &Comment) -> Access {
        moderates(user)
    }
}

fn moderates(user: &User) -> Access {
    if user.role.can_moderate() {
        Access::allow()
    } else {
        Access::deny(Records::ModerateComments.message())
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
