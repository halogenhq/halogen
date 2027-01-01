use laravel::prelude::*;
use serde_json::json;

use crate::version::VersionMissing;
use crate::{Panel, PanelId, PanelUser};

pub(super) fn misses_version(response: &Response) -> bool {
    response.error().is_some_and(|error| error.is::<VersionMissing>())
}

// A visit goes back with a toast, so that its form stays, and any other client reads the status.
pub(super) fn refused<U: PanelUser, P: PanelId>(panel: &Panel<U, P>, is_visit: bool) -> laravel::Result<Response> {
    let message = panel.trans("errors.version_missing", &[]);
    if is_visit && let Some(toast) = panel.notifications.errors.message(message.clone()) {
        toast.send()?;
        return Ok(Redirect::back().into_response());
    }
    Ok((StatusCode::PRECONDITION_REQUIRED, Json(json!({ "message": message }))).into_response())
}
