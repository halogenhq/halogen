use laravel::http::header;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::global_search::{groups, search_term, searched};
use crate::{Panel, PanelId, PanelUser};

const LIMIT: Limit = Limit::per_minute(60);

pub(crate) fn throttle() -> Throttle {
    Throttle::new(LIMIT).bucket("halogen.global-search")
}

// Each resource searches only for a user whom its policy lets `view_any`. The answer is never cached.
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
