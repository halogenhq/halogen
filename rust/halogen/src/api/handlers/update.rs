use laravel::http::{NoContent, StatusCode};
use laravel::prelude::*;
use serde_json::Value;

use super::show::{answer, tag};
use super::{Call, Place, RouteParams, body};
use crate::PanelUser;
use crate::ai::Operation;
use crate::panel::AnyPanel;
use crate::resource::exposed::Updated;

// `If-Match: *` writes whatever the version, as RFC 9110 has it.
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
