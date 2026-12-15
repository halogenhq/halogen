use laravel::http::{Method, header};
use laravel::prelude::*;

use crate::action::queued;
use crate::api::auth;
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser};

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
