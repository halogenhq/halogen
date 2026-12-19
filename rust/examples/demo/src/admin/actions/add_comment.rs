use halogen::ability;
use halogen::action::UrlAction;

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::CommentResource;
use crate::models::{Comment, CommentPolicy, Post};

/// Opens the comment form on the post, as when a reader sends their comment by email and a moderator
/// files it: only staff who moderate comments see it.
pub fn add_comment() -> UrlAction<Post> {
    UrlAction::new("Add comment")
        .label(Newsroom::AddComment)
        .url_with(|post: &Post| CommentResource::create_url_with(|data| data.insert(Comment::post_id, post.id)).ok())
        .visible_for(ability!(CommentPolicy::create))
}
