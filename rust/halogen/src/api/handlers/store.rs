//! A resource's create, `POST {api}/{resource}`.

use laravel::http::{StatusCode, header};
use laravel::prelude::*;

use super::show::{answer, tag};
use super::{Call, Place, RouteParams, body};
use crate::ai::Operation;
use crate::api::problem;
use crate::http::PanelUser;
use crate::panel::AnyPanel;

/// Creates a record from the body's values through the resource's own create: its policy's
/// `create`, its form's validation or the API's own input (see
/// [`ApiAccess::input`](crate::api::ApiAccess::input)), its hooks, its transaction, and its write
/// events with the API as their origin. It answers `201` with the record as the caller reads it, its
/// `ETag` and its URL in `Location`, or with an empty body when the user may not view what they
/// created. Invalid input is a `422` whose pointers name the body's fields, and a resource whose
/// create requires what a script can't send, an upload, a `422` with no pointer.
pub(crate) async fn store<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    mut request: Request,
) -> laravel::Result<Response> {
    let call = Call::new(panel, &request, place, &params, Operation::Create).await?;
    let values = body(&mut request).await?;
    let saved = call
        .exposed()
        .create(values)
        .await
        .map_err(|error| problem::general("values", error))?;
    let location = call.record_url(place, &params, &saved.key);
    let response = match call.exposed().read(&saved.key).await {
        Ok(record) => {
            let tag = tag(&record);
            answer(StatusCode::CREATED, record, tag.as_deref())
        }
        Err(error) if [403, 404].contains(&error.status().as_u16()) => StatusCode::CREATED.into_response(),
        Err(error) => return Err(error),
    };
    Ok(response.with_header(header::LOCATION, location))
}
