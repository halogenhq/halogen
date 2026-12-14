//! The panel's global search, `GET {panel}/global-search?search=…`, which the command palette asks
//! as the user types.

use std::sync::Arc;
use std::time::{Duration, Instant};

use laravel::http::header;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::task;

use crate::PanelId;
use crate::global_search::safe_results;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::schema::GlobalSearchResultGroup;
use crate::{Panel, Resource};

/// How long a search may take in all: a resource whose query hasn't answered by then is left out,
/// so that one slow table never holds the palette's results back.
const BUDGET: Duration = Duration::from_secs(2);

/// How many resources search at once, so that a panel of many searchable resources leaves the
/// database's pool to the other requests.
const CONCURRENCY: usize = 4;

/// The searches one user makes a minute, which the palette's debounce keeps well under.
const LIMIT: Limit = Limit::per_minute(60);

/// The throttle of the endpoint: [`LIMIT`] searches a minute per user, a `429` above.
pub(crate) fn throttle() -> Throttle {
    Throttle::new(LIMIT).bucket("halogen.global-search")
}

/// The records that `?search=` finds across the panel's searchable resources, as JSON groups, one per
/// resource with results, under its plural model label, then one per global search provider with
/// results, under its label (see [`crate::global_search`]).
///
/// Each resource searches as its [`ResourceGlobalSearch::search`](crate::ResourceGlobalSearch::search)
/// does: only for a user whom its policy lets `view_any`, otherwise without a query. A nested resource
/// searches under its parent records, as its
/// [`ResourceGlobalSearch::search_nested`](crate::ResourceGlobalSearch::search_nested) does with the
/// panel's resource of its parent model. The groups follow the resources' `global_search_sort`, a resource without one at 0, and then the order the panel registered them
/// in; the providers' groups follow, in the order the panel added them. The search is trimmed and cut
/// to 1,000 characters, as the list's is, and an empty one answers `[]` without a query. The resources
/// search concurrently, then the providers, within one budget of two seconds, and a resource or a
/// provider that runs over it is left out and logged. The answer is never cached.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Response> {
    let search = search(request.uri().query().unwrap_or_default());
    let groups = if search.is_empty() {
        Vec::new()
    } else {
        groups(&panel, &user, &search, searched(&panel), true).await?
    };
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(groups)).into_response())
}

/// The longest search that a resource matches, as the list's search box and Filament's
/// `HasGlobalSearch` cut it.
const MAX_LENGTH: usize = 1_000;

/// The query string's `search`, trimmed and cut to [`MAX_LENGTH`] characters.
pub(crate) fn search(query: &str) -> String {
    form_urlencoded::parse(query.as_bytes())
        .find(|(key, _)| key == "search")
        .map(|(_, value)| value.trim().chars().take(MAX_LENGTH).collect::<String>())
        .map(|search| search.trim_end().to_owned())
        .unwrap_or_default()
}

/// The groups of `resources`, of the panel's searchable resources in their order, that find a
/// record for `user`, then with `with_providers`, the groups of the panel's providers.
pub(crate) async fn groups<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    search: &str,
    resources: Vec<&Arc<dyn Resource<U>>>,
    with_providers: bool,
) -> laravel::Result<Vec<GlobalSearchResultGroup>> {
    let deadline = Instant::now() + BUDGET;
    let found = task::map(resources, CONCURRENCY, async |resource: &Arc<dyn Resource<U>>| {
        let Some(searchable) = resource.global_search() else {
            return Ok(None);
        };
        let found = match resource.identity().parent_model() {
            None => searchable.search(user, search),
            Some(_) => match panel.parent_of(&**resource) {
                Some(parent) => searchable.search_nested(user, search, &**parent),
                None => return Ok(None),
            },
        };
        let left = deadline.saturating_duration_since(Instant::now());
        match task::timeout(left, found).await {
            Ok(group) => group,
            Err(_) => {
                tracing::warn!(
                    resource = resource.identity().slug(),
                    "the global search left out a resource whose query ran over its budget"
                );
                Ok(None)
            }
        }
    })
    .await?;
    let providers = panel
        .features
        .global_search
        .as_ref()
        .filter(|_| with_providers)
        .map(|search| search.providers.as_slice())
        .unwrap_or_default();
    let provided = task::map(providers.iter(), CONCURRENCY, async |provider| -> laravel::Result<_> {
        let left = deadline.saturating_duration_since(Instant::now());
        let id = provider.id();
        match task::timeout(left, provider.results(user, search)).await {
            Ok(results) => Ok(Some(GlobalSearchResultGroup {
                resource: None,
                provider: Some(id.to_owned()),
                label: provider.label().text(),
                results: safe_results(id, results?),
            })),
            Err(_) => {
                tracing::warn!(
                    provider = id,
                    "the global search left out a provider whose search ran over its budget"
                );
                Ok(None)
            }
        }
    })
    .await?;
    Ok(found
        .into_iter()
        .chain(provided)
        .flatten()
        .filter(|group| !group.results.is_empty())
        .collect())
}

/// The panel's searchable resources in the order their groups show: by `global_search_sort`, a
/// resource without one at 0, and then as the panel registered them. A resource that the panel
/// registers more than once, with a configuration, is searched in its first registration alone, so
/// that a record shows once.
pub(crate) fn searched<U>(panel: &AnyPanel<U>) -> Vec<&Arc<dyn Resource<U>>> {
    let mut resources: Vec<_> = panel
        .resources
        .iter()
        .filter(|resource| resource.global_search().is_some())
        .filter(|resource| {
            panel
                .resource_slugs
                .values()
                .any(|slug| slug == resource.identity().slug())
        })
        .collect();
    resources.sort_by_key(|resource| {
        resource
            .global_search()
            .and_then(|search| search.global_search_sort())
            .unwrap_or(0)
    });
    resources
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_is_trimmed_and_cut_to_a_thousand_characters() {
        assert_eq!(search("search=%20rust%20release%20"), "rust release");
        assert_eq!(search("page=2"), "");
        assert_eq!(search("search=+++"), "");
        let long = format!("search={}", "a".repeat(1_200));
        assert_eq!(search(&long).chars().count(), MAX_LENGTH);
        let cut = format!("search={}%20b", "a".repeat(999));
        assert_eq!(search(&cut), "a".repeat(999), "the cut leaves no trailing space");
    }
}
