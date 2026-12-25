//! The magazine's side of the Redirects plugin (`halogen-redirects`, a crate of the demo's
//! workspace in `plugins/redirects`): who keeps the website's links, and the posts whose old links
//! the plugin keeps as their headlines change.

use std::collections::HashMap;

use halogen_redirects::{PostLinks, RedirectsUser};
use laravel::db::{self, col};
use laravel::str::Str;

use crate::admin::resources::PostResource;
use crate::models::{Role, User};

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

/// The website serves a post under the slug of its title and that of its headline.
impl PostLinks for PostResource {
    const TITLE_FIELD: &'static str = "title";

    async fn link_ending(id: i64, title: &str) -> laravel::Result<String> {
        let publication: Option<String> = db::table("posts")
            .join("publications", col("publications.id").eq(col("posts.publication_id")))
            .filter(col("posts.id").eq(id))
            .value("publications.slug")
            .await?;
        Ok(format!("{}/{}", publication.unwrap_or_default(), title.slug()))
    }

    async fn link_endings() -> laravel::Result<Vec<String>> {
        let posts = db::table("posts")
            .join("publications", col("publications.id").eq(col("posts.publication_id")))
            .select(["publications.slug as publication", "posts.slug as slug"])
            .get::<(String, String)>()
            .await?;
        Ok(posts
            .into_iter()
            .map(|(publication, slug)| format!("{publication}/{slug}"))
            .collect())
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
