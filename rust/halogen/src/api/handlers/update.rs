//! A resource's update, `PATCH {api}/{resource}/{key}`.

use laravel::http::{NoContent, StatusCode};
use laravel::prelude::*;
use serde_json::Value;

use super::show::{answer, tag};
use super::{Call, Place, RouteParams, body};
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::exposed::Updated;

/// Saves the body's fields alone on the record whose route key the path names, through the
/// resource's own update, once the record is still at the version that `If-Match` names (D24):
/// its policy's `update`, its form's validation or the API's own input, its hooks, its transaction,
/// and its write events with the API as their origin. It answers the record as the caller reads it
/// now, with its new `ETag`, or `204` when the save moved it out of what they may read.
///
/// Without `If-Match` it is a `428`. When no tag of `If-Match` names the record's version, or a save
/// changed it since, nothing is written and the answer is a `412` with the record as it is now and
/// its `ETag`. `If-Match: *` writes whatever the version, as RFC 9110 has it. A resource without its
/// version check takes no `If-Match`. Invalid input is a `422` whose pointers name the body's fields.
pub(crate) async fn update<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    mut request: Request,
) -> laravel::Result<Response> {
    let call = Call::new(panel, &request, place, &params, Operation::Update).await?;
    let key = params.key()?;
    let version = match call.precondition(&request, key).await? {
        Some(precondition) if !precondition.holds() => return call.stale(key).await,
        Some(precondition) => precondition.current,
        None => Value::Null,
    };
    let values = body(&mut request).await?;
    match call.exposed().update(key, version, values).await? {
        Updated::Saved(saved) => match call.exposed().read(&saved.key).await {
            Ok(record) => {
                let tag = tag(&record);
                Ok(answer(StatusCode::OK, record, tag.as_deref()))
            }
            // The save moved the record out of what the user may read.
            Err(error) if [403, 404].contains(&error.status().as_u16()) => Ok(NoContent.into_response()),
            Err(error) => Err(error),
        },
        Updated::Stale { .. } => call.stale(key).await,
    }
}
