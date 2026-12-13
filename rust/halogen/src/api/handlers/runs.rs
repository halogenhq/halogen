//! A queued action's run, `GET {api}/runs/{id}`, whose URL the action's `202` gives in `Location`.

use laravel::http::{Method, header};
use laravel::prelude::*;

use crate::action::queued;
use crate::api::auth;
use crate::http::PanelUser;
use crate::tenancy::Segments;
use crate::{Panel, PanelId};

/// How the run goes, for the user who started it, in the panel and under the tenant that it runs
/// in: `{ "id", "action", "status", "progress" }`, its status `queued`, `finished` or `cancelled`
/// and its progress from 0 to 100, with `records`, what it did with each record, once it ended.
/// Another user's run, one of another panel or tenant, and one that started over a day ago are a
/// `404`, and any method but `GET` a `405`.
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    _: Inject<Panel<U, I>>,
    Params(Segments(id)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Response> {
    if ![Method::GET, Method::HEAD].contains(request.method()) {
        return Err(super::not_allowed("GET, HEAD"));
    }
    let caller = auth::caller::<U>(&request)?;
    let run = queued::find_run(&caller.user, &id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(run)).into_response())
}
