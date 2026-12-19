use halogen::action::UrlAction;
use laravel::time::ToSpan;

use crate::admin::newsroom::Newsroom;
use crate::http::handlers::posts;
use crate::models::Post;

/// Opens the post as the website will show it, through a signed link that works for a day, which the
/// writer may send to whoever they interviewed to check their quotes.
pub fn preview_post() -> UrlAction<Post> {
    UrlAction::new("Preview")
        .label(Newsroom::Preview)
        .url_with(|post: &Post| laravel::url::temporary_signed_route(posts::preview, 1.days(), post.id).ok())
        .open_url_in_new_tab()
}
