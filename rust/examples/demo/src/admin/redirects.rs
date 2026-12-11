//! The magazine's side of the Redirects plugin (`halogen-redirects`, a crate of the demo's
//! workspace in `plugins/redirects`): who keeps the website's links, and the posts whose old links
//! the plugin keeps as their headlines change.

use halogen_redirects::{PostLinks, RedirectsUser};

use crate::admin::resources::PostResource;
use crate::models::{Post, Role, User};

/// Editors and admins keep the website's links, viewers read them, and writers and moderators have
/// no need of them.
impl RedirectsUser for User {
    fn can_keep_links(&self) -> bool {
        self.role.can_edit()
    }

    fn can_read_links(&self) -> bool {
        self.role.can_edit() || self.role == Role::Viewer
    }
}

/// The website serves a post at the slug of its headline.
impl PostLinks for PostResource {
    const TITLE_FIELD: &'static str = "title";

    async fn slugs() -> laravel::Result<Vec<String>> {
        Post::query().pluck(Post::slug).await
    }
}
