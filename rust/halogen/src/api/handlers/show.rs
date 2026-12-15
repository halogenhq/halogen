use laravel::http::{StatusCode, header};
use laravel::prelude::*;
use serde_json::Value;

use super::{Call, Place, RouteParams};
use crate::PanelUser;
use crate::ai::Operation;
use crate::api::etag::{etag, none_match_fails};
use crate::panel::AnyPanel;
use crate::resource::exposed::ExposedRecord;

// An `If-None-Match` that names the version is a `304` (RFC 9110, section 13.1.2).
pub(crate) async fn show<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    let call = Call::new(panel, &request, place, &params, Operation::Read).await?;
    let record = call.exposed().read(params.key()?).await?;
    let tag = tag(&record);
    if let (Some(tag), Some(asked)) = (&tag, request.header("if-none-match"))
        && none_match_fails(asked, tag)
    {
        return Ok((
            StatusCode::NOT_MODIFIED,
            [(header::ETAG, tag.as_str()), (header::CACHE_CONTROL, CACHE_CONTROL)],
        )
            .into_response());
    }
    Ok(answer(StatusCode::OK, record, tag.as_deref()))
}

pub(crate) const CACHE_CONTROL: &str = "private, no-cache";

pub(crate) fn tag(record: &ExposedRecord) -> Option<String> {
    record.version.as_ref().map(|version| etag(&record.key, version))
}

pub(crate) fn answer(status: StatusCode, record: ExposedRecord, tag: Option<&str>) -> Response {
    let response = (
        status,
        [(header::CACHE_CONTROL, CACHE_CONTROL)],
        Json(Value::Object(record.attributes)),
    )
        .into_response();
    match tag {
        Some(tag) => response.with_header(header::ETAG, tag),
        None => response,
    }
}
