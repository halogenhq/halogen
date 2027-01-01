use halogen::i18n::Label;
use halogen_webhooks::WebhookEvent;
use laravel::event::Event;
use serde_json::{Value, json};

use crate::http::handlers::posts;
use crate::models::{Post, Publication};

/// A reader posted a comment on the website, which waits for a moderator in the title's queue, whose list follows the
/// title's channel. It carries the comment's ID alone, since every member of the title's staff may hear it.
#[derive(Event)]
#[event(broadcast(private = "comments.{publication}"))]
pub struct CommentPosted {
    /// The title's slug, by which the panel's URLs and its channels name it.
    pub(crate) publication: String,
    pub comment: i64,
}

/// An issue on its way to the readers reached another percent of them, which the Issues list and the issue's page show
/// as it goes.
#[derive(Event)]
#[event(broadcast(private = "issues.{publication}"))]
pub struct IssueReachedReaders {
    /// The title's slug, by which the panel's URLs and its channels name it.
    pub(crate) publication: String,
    pub issue: i64,
}

/// A post that every reader may see came out, or has its date, which the title's syndication partners hear of.
#[derive(Event)]
pub struct PostPublished(pub Post);

impl WebhookEvent for PostPublished {
    const NAME: &'static str = "post.published";

    fn label() -> Label {
        "A post is published".into()
    }

    fn tenant(&self) -> Option<String> {
        Some(title_of(&self.0))
    }

    async fn payload(&self) -> laravel::Result<Value> {
        summary(&self.0).await
    }
}

/// A post that the partners heard of left the website.
#[derive(Event)]
pub struct PostWithdrawn(pub Post);

impl WebhookEvent for PostWithdrawn {
    const NAME: &'static str = "post.withdrawn";

    fn label() -> Label {
        "A post is withdrawn".into()
    }

    fn tenant(&self) -> Option<String> {
        Some(title_of(&self.0))
    }

    async fn payload(&self) -> laravel::Result<Value> {
        summary(&self.0).await
    }
}

fn title_of(post: &Post) -> String {
    format!("Publication:{}", post.publication_id)
}

async fn summary(post: &Post) -> laravel::Result<Value> {
    let publication = Publication::find_or_fail(post.publication_id).await?;
    Ok(json!({
        "id": post.id,
        "title": post.title,
        "url": posts::url(&publication, post)?,
        "published_at": post.published_at,
    }))
}
