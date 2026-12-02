mod change_author;
mod publish;

use halogen::Icon;
use halogen::action::UrlAction;

pub use change_author::{ChangeAuthor, ChangeAuthorInput};
pub use publish::{Publish, PublishInput};

use crate::models::Post;

/// Opens where an imported post was first published, on the posts that have such an address.
pub fn open_original() -> UrlAction<Post> {
    UrlAction::new("Open original")
        .icon(Icon::ExternalLink)
        .url(|post: &Post| post.canonical_url.clone())
        .open_url_in_new_tab()
}
