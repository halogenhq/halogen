//! The panel's global search, `GET {panel}/global-search?search=…`, which the command palette asks
//! as the user types.

use laravel::http::header;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::global_search::{groups, search_term, searched};
use crate::http::PanelUser;
use crate::{Panel, PanelId};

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
    let search = search_term(request.uri().query().unwrap_or_default());
    let groups = if search.is_empty() {
        Vec::new()
    } else {
        groups(&panel, &user, &search, searched(&panel), true).await?
    };
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(groups)).into_response())
}
