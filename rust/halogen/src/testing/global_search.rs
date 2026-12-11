use std::fmt::Display;
use std::sync::{Arc, Mutex, PoisonError};

use laravel::testing::TestResponse;
use laravel::url::RouteParam;

use super::contract::{Wire, assert_contract};
use crate::global_search::GlobalSearchProvider;
use crate::i18n::Label;
use crate::resource::{BoxFuture, key_segment};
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
        self.groups
            .iter()
            .filter_map(|group| group.resource.as_deref())
            .collect()
    }

    /// The IDs of the global search providers with a group of results, in the order of their groups.
    pub fn providers(&self) -> Vec<&str> {
        self.groups
            .iter()
            .filter_map(|group| group.provider.as_deref())
            .collect()
    }

    /// Asserts that the global search provider `id` has a group of results whose titles are `titles`,
    /// in their order.
    ///
    /// # Panics
    ///
    /// When it has no group, or its titles differ.
    #[track_caller]
    pub fn assert_global_search_provider_results(&self, id: &str, titles: &[&str]) -> &Self {
        let Some(group) = self.groups.iter().find(|group| group.provider.as_deref() == Some(id)) else {
            panic!(
                "expected a group of the provider `{id}`, but the providers are {:?}",
                self.providers()
            );
        };
        let found: Vec<&str> = group.results.iter().map(|result| result.title.as_str()).collect();
        assert_eq!(found, titles, "the results of the global search provider `{id}`");
        self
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
        self.groups.iter().find(|group| group.resource.as_deref() == Some(slug))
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

/// A global search provider that searches nothing, for a test of a panel whose host or plugin adds
/// its own: it answers every search with the results that [`result`](Self::result) gave it, and
/// records each search, which its assertions read. A clone shares what it records, so a test keeps one:
///
/// ```ignore
/// let help = FakeGlobalSearchProvider::new("help-center", "Help center").result("Writing a post", "/help/posts");
/// let panel = admin_panel().global_search_provider(help.clone());
///
/// app.get("/admin/global-search?search=post").acting_as(&editor).await
///     .assert_global_search()
///     .assert_global_search_provider_results("help-center", &["Writing a post"]);
/// help.assert_searched("post");
/// ```
pub struct FakeGlobalSearchProvider {
    id: &'static str,
    label: &'static str,
    results: Vec<GlobalSearchResult>,
    searches: Arc<Mutex<Vec<String>>>,
}

impl Clone for FakeGlobalSearchProvider {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            label: self.label,
            results: self.results.clone(),
            searches: Arc::clone(&self.searches),
        }
    }
}

impl std::fmt::Debug for FakeGlobalSearchProvider {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FakeGlobalSearchProvider")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl FakeGlobalSearchProvider {
    /// A provider whose ID is `id` and whose group the palette heads with `label`, which finds nothing.
    pub fn new(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            results: Vec::new(),
            searches: Arc::default(),
        }
    }

    /// Adds a result titled `title`, which opens `url`, to what every search finds.
    #[must_use]
    pub fn result(mut self, title: impl Into<String>, url: impl Into<String>) -> Self {
        self.results.push(GlobalSearchResult {
            title: title.into(),
            url: url.into(),
            details: Vec::new(),
            actions: Vec::new(),
        });
        self
    }

    /// The searches that the provider ran, in their order.
    pub fn searches(&self) -> Vec<String> {
        self.searches.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Asserts that the provider ran the search `search`, as the panel trimmed it.
    ///
    /// # Panics
    ///
    /// When it didn't.
    #[track_caller]
    pub fn assert_searched(&self, search: &str) {
        let searches = self.searches();
        assert!(
            searches.iter().any(|searched| searched == search),
            "the global search provider `{}` never searched {search:?}, but searched {searches:?}",
            self.id,
        );
    }

    /// Asserts that the provider ran no search.
    ///
    /// # Panics
    ///
    /// When it ran one.
    #[track_caller]
    pub fn assert_nothing_searched(&self) {
        let searches = self.searches();
        assert!(
            searches.is_empty(),
            "the global search provider `{}` searched {searches:?}",
            self.id,
        );
    }
}

impl<U: Send + Sync + 'static> GlobalSearchProvider<U> for FakeGlobalSearchProvider {
    fn id(&self) -> &'static str {
        self.id
    }

    fn label(&self) -> Label {
        self.label.into()
    }

    fn results<'a>(&'a self, _user: &'a U, search: &'a str) -> BoxFuture<'a, Vec<GlobalSearchResult>> {
        self.searches
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(search.to_owned());
        let results = self.results.clone();
        Box::pin(async move { Ok(results) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[laravel::test]
    async fn the_fake_provider_finds_its_results_and_records_each_search() -> laravel::Result<()> {
        let help = FakeGlobalSearchProvider::new("help-center", "Help center").result("Writing a post", "/help/posts");
        let observed = help.clone();
        observed.assert_nothing_searched();
        let found = GlobalSearchProvider::<()>::results(&help, &(), "post").await?;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "Writing a post");
        assert_eq!(found[0].url, "/help/posts");
        observed.assert_searched("post");
        assert_eq!(observed.searches(), ["post"]);
        assert_eq!(GlobalSearchProvider::<()>::id(&help), "help-center");
        Ok(())
    }

    #[test]
    #[should_panic(expected = "never searched \"tag\"")]
    fn the_fake_provider_fails_the_assertion_of_a_search_it_never_ran() {
        FakeGlobalSearchProvider::new("help-center", "Help center").assert_searched("tag");
    }

    #[test]
    fn a_url_s_path_leaves_its_scheme_and_host_out() {
        assert_eq!(path("http://localhost/admin/posts/1/edit"), "/admin/posts/1/edit");
        assert_eq!(path("/admin/tags?edit=3"), "/admin/tags?edit=3");
        assert_eq!(path("https://forge.example"), "");
    }
}
