//! The magazine's side of the Redirects plugin (`halogen-redirects`, a crate of the demo's
//! workspace in `plugins/redirects`): who keeps the website's links, and the posts whose old links
//! the plugin keeps as their headlines change.

use std::collections::HashMap;

use halogen_redirects::{PostLinks, RedirectsUser};
use laravel::db::{self, col};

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

    // The titles alone: a model's query would read each post's article too.
    async fn titles(ids: Vec<i64>) -> laravel::Result<HashMap<i64, String>> {
        let titles = db::table("posts")
            .select(["id", "title"])
            .filter(col("id").is_in(ids))
            .get::<(i64, String)>()
            .await?;
        Ok(titles.into_iter().collect())
    }
}
