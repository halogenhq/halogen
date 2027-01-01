//! The magazine's side of the Redirects plugin: who manages the website's redirects, and where the website serves the
//! posts, whose old addresses the plugin keeps as their headlines change.

use halogen_redirects::{HasLink, Redirects, RedirectsUser};
use laravel::model::Column;

use crate::admin::navigation::WebsiteCluster;
use crate::models::{Post, Publication, Role, User};

/// The redirects and the missing pages in the Website cluster. Both titles share the website, so either one's editors
/// see them all.
pub fn redirects() -> Redirects {
    Redirects::default()
        .owner::<Post>()
        .missing_pages()
        .across_tenants()
        .cluster::<WebsiteCluster>()
}

/// Editors and admins manage the redirects, viewers see them, and writers and moderators have no need of them.
impl RedirectsUser for User {
    fn can_manage_redirects(&self) -> bool {
        self.role.can_edit()
    }

    fn can_view_redirects(&self) -> bool {
        self.role.can_edit() || self.role == Role::Viewer
    }
}

/// The website serves a post under the slug of its title and that of its headline.
impl HasLink for Post {
    const COLUMN: Column<Self, String> = Self::slug;

    async fn link(&self, slug: &str) -> laravel::Result<Option<String>> {
        let publication = Publication::query()
            .filter(Publication::id.eq(self.publication_id))
            .value(Publication::slug)
            .await?;
        Ok(publication.map(|publication| format!("/read/{publication}/{slug}")))
    }
}
