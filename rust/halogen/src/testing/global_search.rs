use std::fmt::Display;

use laravel::testing::TestResponse;
use laravel::url::RouteParam;

use super::contract::{Wire, assert_contract};
use crate::resource::key_segment;
use crate::schema::{GlobalSearchResult, GlobalSearchResultGroup};
use crate::{ModelResource, Resource, ResourcePage};

/// Asserts on the answer of the panel's global search, which
/// [`TestPanel::global_search`](super::TestPanel::global_search) asks:
///
/// ```ignore
/// app.halogen::<User>()
///     .global_search("release")
///     .acting_as(&editor)
///     .await
///     .assert_global_search()
///     .assert_global_search_result::<PostResource>(post.id)
///     .assert_global_search_result_url::<PostResource, _>(post.id, ResourcePage::View(&post.id))
///     .assert_global_search_group_missing::<SubscriberResource>();
/// ```
pub trait AssertsGlobalSearch {
    /// Reads the response's groups of results.
    ///
    /// # Panics
    ///
    /// When the search failed, such as with a `429`, or its answer isn't the groups' JSON.
    fn assert_global_search(&self) -> AssertableGlobalSearch;
}

impl AssertsGlobalSearch for TestResponse {
    #[track_caller]
    fn assert_global_search(&self) -> AssertableGlobalSearch {
        let status = self.status();
        assert!(
            status.is_success(),
            "expected the global search's results, but the request failed with {status}: {}",
            self.text()
        );
        assert_eq!(
            self.header("cache-control"),
            Some("no-store"),
            "the global search's results are never cached"
        );
        let json = self.json();
        assert_contract(Wire::GlobalSearch, "the global search's results", &json);
        let groups = serde_json::from_value(json)
            .unwrap_or_else(|error| panic!("expected the global search's groups, which don't parse: {error}"));
        AssertableGlobalSearch { groups }
    }
}

/// The groups of results of a global search, one per resource that found a record, in the order the
/// palette shows them. A result is a record's when its URL is the record's View or edit page.
#[derive(Debug, Clone)]
pub struct AssertableGlobalSearch {
    groups: Vec<GlobalSearchResultGroup>,
}

impl AssertableGlobalSearch {
    /// The groups, as the palette receives them.
    pub fn groups(&self) -> &[GlobalSearchResultGroup] {
        &self.groups
    }

    /// The resources' slugs, in the order of their groups.
    pub fn resources(&self) -> Vec<&str> {
        self.groups.iter().map(|group| group.resource.as_str()).collect()
    }

    /// Asserts that the resource `R` has a group of results.
    #[track_caller]
    pub fn assert_global_search_group<R: SearchedResource>(&self) -> &Self {
        let slug = slug::<R>();
        assert!(
            self.group(&slug).is_some(),
            "expected a group of `{slug}`, but the groups are {:?}",
            self.resources()
        );
        self
    }

    /// Asserts that the resource `R` has no group of results: it found nothing, or its policy doesn't
    /// let the user `view_any` its records.
    #[track_caller]
    pub fn assert_global_search_group_missing<R: SearchedResource>(&self) -> &Self {
        let slug = slug::<R>();
        assert!(
            self.group(&slug).is_none(),
            "expected no group of `{slug}`, but the search found {:?}",
            self.titles(&slug)
        );
        self
    }

    /// Asserts that the record of `R` whose route key is `key` is a result.
    #[track_caller]
    pub fn assert_global_search_result<R: SearchedResource>(&self, key: impl Display) -> &Self {
        let slug = slug::<R>();
        assert!(
            self.result::<R>(&key.to_string()).is_some(),
            "expected the `{slug}` record `{key}` among the results, but `{slug}` found {:?}",
            self.urls(&slug)
        );
        self
    }

    /// Asserts that the record of `R` whose route key is `key` isn't a result.
    #[track_caller]
    pub fn assert_global_search_result_missing<R: SearchedResource>(&self, key: impl Display) -> &Self {
        let slug = slug::<R>();
        if let Some(result) = self.result::<R>(&key.to_string()) {
            panic!(
                "expected the `{slug}` record `{key}` not to be a result, but it is, as \"{}\" at {}",
                result.title, result.url
            );
        }
        self
    }

    /// Asserts that the record of `R` whose route key is `key` is a result that links to `page`, as
    /// `ResourcePage::Edit(&post.id)` for a user whom the policy lets edit the post but not view it.
    #[track_caller]
    pub fn assert_global_search_result_url<R: SearchedResource, K: RouteParam + ?Sized>(
        &self,
        key: impl Display,
        page: ResourcePage<'_, K>,
    ) -> &Self {
        let slug = slug::<R>();
        let Some(result) = self.result::<R>(&key.to_string()) else {
            panic!(
                "expected the `{slug}` record `{key}` among the results, but `{slug}` found {:?}",
                self.urls(&slug)
            );
        };
        let expected = page_path::<R>(&slug, &page);
        assert!(
            path(&result.url).ends_with(&expected),
            "expected the `{slug}` record `{key}` to link to `{expected}`, but it links to {}",
            result.url
        );
        self
    }

    fn group(&self, slug: &str) -> Option<&GlobalSearchResultGroup> {
        self.groups.iter().find(|group| group.resource == slug)
    }

    /// The result of the record whose route key is `key`: the one that links to its View or edit
    /// page.
    fn result<R: SearchedResource>(&self, key: &str) -> Option<&GlobalSearchResult> {
        let slug = slug::<R>();
        let pages = [
            page_path::<R>(&slug, &ResourcePage::View(key)),
            page_path::<R>(&slug, &ResourcePage::Edit(key)),
        ];
        self.group(&slug)?
            .results
            .iter()
            .find(|result| pages.iter().any(|page| path(&result.url).ends_with(page.as_str())))
    }

    fn titles(&self, slug: &str) -> Vec<&str> {
        self.group(slug)
            .map(|group| group.results.iter().map(|result| result.title.as_str()).collect())
            .unwrap_or_default()
    }

    fn urls(&self, slug: &str) -> Vec<&str> {
        self.group(slug)
            .map(|group| group.results.iter().map(|result| result.url.as_str()).collect())
            .unwrap_or_default()
    }
}

/// A resource whose records the global search finds, as `PostResource`.
pub trait SearchedResource: ModelResource + Resource<<Self as ModelResource>::User> + Default {}

impl<R: ModelResource + Resource<<R as ModelResource>::User> + Default> SearchedResource for R {}

fn slug<R: SearchedResource>() -> String {
    R::default().identity().slug().to_owned()
}

/// The end of the URL of `page` of the resource at `slug`, after the panel's path: its list's
/// segment and the record's, or a simple resource's list with its edit modal.
fn page_path<R: SearchedResource>(slug: &str, page: &ResourcePage<'_, impl RouteParam + ?Sized>) -> String {
    match page {
        ResourcePage::Index => format!("/{slug}"),
        ResourcePage::Create => format!("/{slug}/create"),
        ResourcePage::View(key) => format!("/{slug}/{}", key_segment(&key.to_route_param())),
        ResourcePage::Edit(key) if R::default().identity().is_simple() => {
            let query = form_urlencoded::Serializer::new(String::new())
                .append_pair("edit", &key.to_route_param())
                .finish();
            format!("/{slug}?{query}")
        }
        ResourcePage::Edit(key) => format!("/{slug}/{}/edit", key_segment(&key.to_route_param())),
    }
}

/// The path and query of `url`, without its scheme and host.
fn path(url: &str) -> &str {
    match url.split_once("://") {
        Some((_, rest)) => rest.find('/').map_or("", |start| &rest[start..]),
        None => url,
    }
}

#[cfg(test)]
mod tests {
    use super::path;

    #[test]
    fn a_url_s_path_leaves_its_scheme_and_host_out() {
        assert_eq!(path("http://localhost/admin/posts/1/edit"), "/admin/posts/1/edit");
        assert_eq!(path("/admin/tags?edit=3"), "/admin/tags?edit=3");
        assert_eq!(path("https://forge.example"), "");
    }
}
