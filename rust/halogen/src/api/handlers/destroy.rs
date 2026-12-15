use laravel::http::{NoContent, StatusCode};
use laravel::prelude::*;

use super::{Call, Place, RouteParams};
use crate::PanelUser;
use crate::action::version_text;
use crate::ai::Operation;
use crate::api::etag::IfMatch;
use crate::panel::AnyPanel;

// The delete checks `If-Match`'s version again on the record it locks, unless it is `*`.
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
