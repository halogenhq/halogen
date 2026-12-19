use halogen::Icon;
use halogen::action::UrlAction;

use crate::admin::newsroom::Newsroom;
use crate::models::Post;

/// Opens where a syndicated post first ran, on the posts that have such an address.
pub fn open_original() -> UrlAction<Post> {
    UrlAction::new("Open original")
        .label(Newsroom::OpenOriginal)
        .icon(Icon::ExternalLink)
        .url_with(|post: &Post| post.canonical_url.clone())
        .open_url_in_new_tab()
}
