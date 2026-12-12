use laravel::http::Created;
use laravel::model::create;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::events::CommentPosted;
use crate::models::{Comment, Post, Publication, Visibility};

#[laravel::input(fills = Comment)]
#[validate(anyone)]
pub struct NewComment {
    #[validate(required, max_length(255))]
    pub author_name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub author_email: String,
    #[validate(required, max_length(10_000))]
    pub body: String,
}

/// A reader's comment on a public post that takes comments, which the website saves for a moderator with the address
/// it came from, and announces to the title's moderation queue.
pub async fn store(post: Post, comment: ValidRequest<NewComment>) -> laravel::Result<Created<Value>> {
    if !post.published || !post.comments_enabled || post.visibility != Visibility::Public {
        return Err(laravel::abort(404));
    }
    let publication = Publication::find(post.publication_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let (input, request) = comment.into_parts();
    let comment = create!(Comment {
        post: &post,
        ip_address: request.ip().to_string(),
        ..input
    })
    .await?;
    CommentPosted {
        publication: publication.slug,
        comment: comment.id,
    }
    .dispatch()
    .await?;
    Ok(Created(json!({ "status": comment.status })))
}
