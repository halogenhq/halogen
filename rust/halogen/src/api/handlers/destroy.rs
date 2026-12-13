//! A resource's delete, `DELETE {api}/{resource}/{key}`.

use laravel::http::{NoContent, StatusCode};
use laravel::prelude::*;

use super::{Call, Place, RouteParams};
use crate::action::version_text;
use crate::ai::Operation;
use crate::api::etag::IfMatch;
use crate::http::PanelUser;
use crate::panel::AnyPanel;

/// Deletes the record whose route key the path names as the panel's `DeleteAction` does, once it is
/// still at the version that `If-Match` names: in the resource's scope, under its policy's `delete`,
/// into the trash when the resource soft-deletes, with its hooks, its write events with the API as
/// their origin, and its log. It answers `204`. The preconditions are an update's (see
/// [`update`](super::update::update)): a `428` without `If-Match` and a `412` with the record as it is
/// now for another version, which the delete checks again on the record it locks, unless `If-Match`
/// is `*`, which deletes whatever the version.
pub(crate) async fn destroy<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    let call = Call::new(panel, &request, place, &params, Operation::Delete).await?;
    let key = params.key()?;
    let is_any = request
        .header("if-match")
        .is_some_and(|header| IfMatch::parse(header) == IfMatch::Any);
    let version = match call.precondition(&request, key).await? {
        Some(precondition) if !precondition.holds() => return call.stale(key).await,
        Some(precondition) if !is_any => Some(version_text(&precondition.current)),
        _ => None,
    };
    match call.exposed().delete(key, version.as_deref()).await {
        Ok(()) => Ok(NoContent.into_response()),
        // A save changed the record between the precondition's read and the delete's lock.
        Err(error) if error.status() == StatusCode::CONFLICT => call.stale(key).await,
        Err(error) => Err(error),
    }
}
