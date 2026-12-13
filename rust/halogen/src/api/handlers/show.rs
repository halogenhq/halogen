//! One of a resource's records, `GET {api}/{resource}/{key}`.

use laravel::http::{StatusCode, header};
use laravel::prelude::*;
use serde_json::Value;

use super::{Call, Place, RouteParams};
use crate::ai::Operation;
use crate::api::etag::{etag, none_match_fails};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::exposed::ExposedRecord;

/// The record whose route key the path names, as its View page projects it for the caller (D11),
/// or as the resource's API representation answers for it, with its version as its `ETag` (D24).
/// An `If-None-Match` that names the version is a `304` with no body (RFC 9110, section 13.1.2). A
/// resource without its version check sends no `ETag`. A key outside the user's scope is a `404`, and
/// a record that the policy doesn't let them view a `403`.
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

/// How a client keeps a record: for itself alone, asking again each time it reads it.
pub(crate) const CACHE_CONTROL: &str = "private, no-cache";

/// The record's `ETag`, if its resource checks versions.
pub(crate) fn tag(record: &ExposedRecord) -> Option<String> {
    record.version.as_ref().map(|version| etag(&record.key, version))
}

/// The response of `status` with `record` as its body, and its `ETag`.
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
