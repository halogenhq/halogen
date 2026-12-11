use halogen::Icon;
use halogen::action::UrlAction;

use crate::admin::resources::CommentResource;
use crate::models::{Comment, Post};

/// Opens the comment form on the post, as when a reader sends their comment by email and a moderator
/// files it.
pub fn add_comment() -> UrlAction<Post> {
    UrlAction::new("Add comment")
        .icon(Icon::MessageSquarePlus)
        .url_using(|post: &Post| CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id)).ok())
}
