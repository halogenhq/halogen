use halogen::action::{Actions, EditAction};
use halogen::form::prime::Text;
use halogen::form::{Form, TextInput, Textarea};
use halogen::{Icon, Input};
use serde::{Deserialize, Serialize};

use crate::admin::actions::SharePreview;
use crate::admin::resources::PostResource;
use crate::models::{Post, User};

/// What a search engine shows of a post.
#[derive(Input, Serialize, Deserialize)]
pub struct SearchListing {
    /// The SEO title, or the headline while nobody shortened it.
    pub title: String,
    pub slug: String,
    /// The excerpt, which engines show under the title.
    pub description: Option<String>,
    /// Where a syndicated post first ran, which engines list in its place.
    pub canonical_url: Option<String>,
}

/// A post's listing in search engines, a page of its own beside its View and edit pages: the editors
/// check what a reader sees in the results before the post goes out. It only reads, so every member of
/// staff who may view the post opens it, and the edit page changes what it shows. An editor goes there
/// from the header, or makes the link that shows the whole preview.
#[halogen::page(resource = PostResource, title = "SEO preview", navigation_icon = Icon::Search)]
impl halogen::RecordPage for SeoPreviewPage {
    fn components(form: Form<SearchListing>) -> Form<SearchListing> {
        form.components((
            Text::new("Engines cut a title after about 60 characters and a description after about 160"),
            TextInput::new(SearchListing::title).max_length(60),
            TextInput::new(SearchListing::slug).prefix("/"),
            Textarea::new(SearchListing::description).max_length(160).autosize(),
            TextInput::new(SearchListing::canonical_url)
                .label("Canonical URL")
                .url(),
        ))
    }

    async fn mount(_user: &User, post: &Post) -> laravel::Result<SearchListing> {
        Ok(SearchListing {
            title: post.seo_title.clone().unwrap_or_else(|| post.title.clone()),
            slug: post.slug.clone(),
            description: post.excerpt.clone(),
            canonical_url: post.canonical_url.clone(),
        })
    }

    fn header_actions(actions: Actions<PostResource>) -> Actions<PostResource> {
        actions.add::<EditAction>().add::<SharePreview>()
    }
}
