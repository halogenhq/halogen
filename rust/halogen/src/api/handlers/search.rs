//! The API's search, `GET {panel}/api/search?search=…`, which [`Api::search`](crate::api::Api::search)
//! serves: the panel's global search over the resources that the API lets the caller read.

use laravel::http::header;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};

use crate::ai::{self, Operation};
use crate::api::auth;
use crate::http::PanelUser;
use crate::http::handlers::global_search;
use crate::{Panel, PanelId};

/// The searches that one user makes a minute through the API, as the palette's.
const LIMIT: Limit = Limit::per_minute(60);

/// The records that `?search=` finds, as the palette's groups, one per resource with results under
/// its plural label, each result linked to its page. A resource is searched when its `ApiAccess`
/// opens its reads, the credential grants `read` on it and its policy lets the user `view_any`, and
/// each record as its global search keeps it for the user. A resource that keeps fields out of the
/// API is left out, since a match in one of them would tell its value, and so are the panel's
/// global search providers, which open nothing to the API. The search is trimmed and cut as the
/// palette's, an empty one answers `[]`, and the answer is never cached.
///
/// # Errors
///
/// A `429` past [`LIMIT`] searches a minute for the user.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    request: Request,
) -> laravel::Result<Response> {
    let caller = auth::caller::<U>(&request)?;
    let user = serde_json::to_string(&caller.user.auth_id())?;
    rate_limit::attempt(
        &format!("halogen.api-search|{}|user:{user}", panel.channel_path()),
        LIMIT,
    )
    .await??;
    let search = global_search::search(request.uri().query().unwrap_or_default());
    if search.is_empty() {
        return Ok(([(header::CACHE_CONTROL, "no-store")], Json(Vec::<()>::new())).into_response());
    }
    let mut searched = Vec::new();
    for resource in global_search::searched(&panel) {
        let access = resource.schema().api_access();
        if !access.excluded_fields().is_empty() {
            continue;
        }
        let decision = ai::can(
            &caller.user,
            &caller.grant,
            &**resource,
            access,
            Operation::Search,
            None,
        )
        .await?;
        if decision.is_allowed() {
            searched.push(resource);
        }
    }
    let groups = global_search::groups(&panel, &caller.user, &search, searched, false).await?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(groups)).into_response())
}
