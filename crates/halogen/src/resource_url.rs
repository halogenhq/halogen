//! The URLs of a resource's pages.

use laravel::auth::Authenticatable;
use laravel::url::{self, RouteParam};
use serde::Serialize;

use crate::http::handlers::resources;

/// A page of a resource, whose URL [`ResourcePage::url`] gives. `#[halogen::resource]` types `K`
/// as the model's route key, so that `PostResource::url(ResourcePage::Edit(&post.id))` links to a
/// post's edit page and a key of another type doesn't compile.
#[derive(Debug)]
pub enum ResourcePage<'a, K: ?Sized> {
    /// The list.
    Index,
    /// The create page.
    Create,
    /// The edit page of the record with the key.
    Edit(&'a K),
    /// The View page of the record with the key.
    View(&'a K),
}

impl<K: RouteParam + ?Sized> ResourcePage<'_, K> {
    /// The absolute URL of this page of the resource at `slug`, in the panel of the users `U`. The
    /// URL follows the panel's path, and the key is one path segment however it reads.
    ///
    /// # Errors
    ///
    /// Fails when no panel of the users `U` is registered.
    pub fn url<U: Authenticatable + Serialize>(&self, slug: &str) -> laravel::Result<String> {
        match self {
            Self::Index => url::route(resources::index::<U>, slug),
            Self::Create => url::route(resources::create::<U>, slug),
            Self::Edit(key) => url::route(resources::edit::<U>, (slug, key)),
            Self::View(key) => url::route(resources::show::<U>, (slug, key)),
        }
    }
}

/// Where a resource's create or edit page goes once it saves, for every resource of a panel (see
/// [`Panel::resource_create_page_redirect`](crate::Panel::resource_create_page_redirect)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedirectPage {
    /// The list.
    Index,
    /// The saved record's edit page.
    Edit,
    /// The saved record's View page.
    View,
}
