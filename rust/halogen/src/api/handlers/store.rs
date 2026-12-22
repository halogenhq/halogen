use laravel::http::{StatusCode, header};
use laravel::prelude::*;

use super::show::{answer, tag};
use super::{Call, Place, RouteParams, body};
use crate::PanelUser;
use crate::ai::Operation;
use crate::api::problem;
use crate::panel::AnyPanel;
use crate::records::ResourceError;

pub(crate) async fn store<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    mut request: Request,
) -> laravel::Result<Response> {
    let call = Call::new(panel, &request, place, &params, Operation::Create).await?;
    let values = body(&mut request).await?;
    let saved = call
        .records()
        .create(values)
        .await
        .map_err(|error| problem::general("values", error.into()))?;
    let location = call.record_url(place, &params, &saved.key);
    if !call.reads() {
        return Ok(StatusCode::CREATED
            .into_response()
            .with_header(header::LOCATION, location));
    }
    let response = match call.records().read(&saved.key).await {
        Ok(record) => {
            let tag = tag(&record);
            answer(StatusCode::CREATED, record, tag.as_deref())
        }
        Err(ResourceError::NotFound | ResourceError::Forbidden(_)) => StatusCode::CREATED.into_response(),
        Err(error) => return Err(error.into()),
    };
    Ok(response.with_header(header::LOCATION, location))
}
