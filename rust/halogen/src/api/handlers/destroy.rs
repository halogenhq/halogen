//! A resource's delete, `DELETE {api}/{resource}/{key}`.

use laravel::http::NoContent;
use laravel::prelude::*;

use super::{Call, Place, RouteParams};
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::panel::AnyPanel;

/// Deletes the record whose route key the path names as the panel's `DeleteAction` does, once it is
/// still at the version that `If-Match` names: in the resource's scope, under its policy's `delete`,
/// into the trash when the resource soft-deletes, with its hooks, its write events with the API as
/// their origin, and its log. It answers `204`. The preconditions are an update's (see
/// [`update`](super::update::update)): a `428` without `If-Match` and a `412` with the record as it is
/// now for another version.
pub(crate) async fn destroy<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    let call = Call::new(panel, &request, place, &params, Operation::Delete).await?;
    let key = params.key()?;
    if call
        .precondition(&request, key)
        .await?
        .is_some_and(|precondition| !precondition.holds())
    {
        return call.stale(key).await;
    }
    call.exposed().delete(key).await?;
    Ok(NoContent.into_response())
}
