use laravel::http::{StatusCode, header};
use laravel::prelude::*;
use laravel::session::Session;

use crate::accounts::idle::{self, PATH};
use crate::http::middleware::WriteSession;
use crate::schema::props::IdleStatus;
use crate::{Panel, PanelId, PanelUser};

pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.get(PATH, show::<U, I>).without_middleware::<WriteSession>();
    route.post(PATH, store::<U, I>);
}

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
) -> laravel::Result<Response> {
    let seconds_left = idle::seconds_left(&panel, &session, &user)?.ok_or_else(|| laravel::abort(404))?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(IdleStatus { seconds_left })).into_response())
}

// `SessionLoaded` counted the request.
pub(crate) async fn store<U: PanelUser, I: PanelId>(panel: Inject<Panel<U, I>>) -> laravel::Result<StatusCode> {
    if !idle::is_counted(&panel).await? {
        return Err(laravel::abort(404));
    }
    Ok(StatusCode::NO_CONTENT)
}
