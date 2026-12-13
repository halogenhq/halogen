//! The API's errors as RFC 9457's problem details, `application/problem+json`, which the contract
//! describes as `Problem`: the status's reason phrase as the `title`, since the `type` is left out
//! and so is `about:blank` (RFC 9457, section 4.2.1), the error's message as the `detail` of a
//! client error, one entry of `errors` per failed input with its JSON Pointer (RFC 6901), and, for a
//! `412`, the record as it is now, which [`precondition_failed`] answers.
//!
//! The panel's provider registers [`respond`] with the application's error handler, so every error
//! of a request under the API's path becomes a problem: a handler's, a middleware's such as the
//! throttle's `429` or the body limit's `413`, and the router's `404` and `405`.

use laravel::http::{HeaderMap, HeaderValue, StatusCode, header};
use laravel::prelude::*;
use laravel::rate_limit::TooManyAttempts;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::panel::AnyPanel;

/// The media type of a problem (RFC 9457, section 3).
pub(crate) const CONTENT_TYPE: &str = "application/problem+json";

/// A problem's body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Problem {
    pub(crate) title: String,
    pub(crate) status: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) detail: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) errors: Vec<ProblemError>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) record: Option<Value>,
}

/// An input that failed, or a failure that no input fits when it has no pointer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ProblemError {
    pub(crate) detail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) pointer: Option<String>,
}

impl Problem {
    /// The problem of `error`, which the response that the application rendered for it answers
    /// with `status`.
    pub(crate) fn of(error: &laravel::Error, status: StatusCode) -> Self {
        if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
            return Self::invalid(invalid);
        }
        let status = match error.is::<TooManyAttempts>() {
            true => StatusCode::TOO_MANY_REQUESTS,
            false if status.is_client_error() || status.is_server_error() => status,
            false => error.status(),
        };
        let mut problem = Self::status(status);
        if status.is_client_error() {
            let message = error.to_string();
            problem.detail = (message != problem.title).then_some(message);
        }
        problem
    }

    /// The problem of `status` alone.
    fn status(status: StatusCode) -> Self {
        Self {
            title: status.canonical_reason().unwrap_or("Error").to_owned(),
            status: status.as_u16(),
            detail: None,
            errors: Vec::new(),
            record: None,
        }
    }

    /// A `422` with the first message of each failed input, and its pointer.
    fn invalid(invalid: &InvalidInput) -> Self {
        let mut problem = Self::status(StatusCode::UNPROCESSABLE_ENTITY);
        problem.detail = Some(invalid.to_string());
        problem.errors = invalid
            .errors()
            .iter()
            .filter_map(|(key, messages)| {
                Some(ProblemError {
                    detail: messages.first()?.clone(),
                    pointer: pointer(key),
                })
            })
            .collect();
        problem
    }

    /// The response, with `headers` but those of a body that it replaces and those that lead the
    /// client elsewhere.
    pub(crate) fn into_response_with(self, headers: &HeaderMap) -> laravel::Result<Response> {
        let status = StatusCode::from_u16(self.status)?;
        let mut response = (status, serde_json::to_vec(&self)?).into_response();
        for (name, value) in headers {
            if ![
                header::CONTENT_TYPE,
                header::CONTENT_LENGTH,
                header::LOCATION,
                header::REFRESH,
                header::SET_COOKIE,
            ]
            .contains(name)
            {
                response.headers_mut().append(name, value.clone());
            }
        }
        response
            .headers_mut()
            .insert(header::CONTENT_TYPE, HeaderValue::from_static(CONTENT_TYPE));
        Ok(response)
    }
}

/// A `412`: the record changed since the version that the request's `If-Match` names, so nothing
/// was written. The problem holds `record` as it is now, and the response its `etag`, which the
/// client sends again once it has read the record.
///
/// # Errors
///
/// Fails when the problem doesn't serialize.
pub(crate) fn precondition_failed(record: Value, etag: Option<&str>) -> laravel::Result<Response> {
    let mut problem = Problem::status(StatusCode::PRECONDITION_FAILED);
    problem.detail = Some(
        "The record changed since the version that `If-Match` names, so nothing was written: read it as it is \
         now, then send its `ETag` again."
            .to_owned(),
    );
    problem.record = Some(record);
    let mut headers = HeaderMap::new();
    if let Some(etag) = etag {
        headers.insert(header::ETAG, HeaderValue::from_str(etag)?);
    }
    problem.into_response_with(&headers)
}

/// The `422` of `error`, invalid input of a query string, which no JSON Pointer locates (RFC 6901
/// points into the body): one entry for each failure, with no pointer, whose detail names the
/// parameter, as `filter[fee]`.
///
/// # Errors
///
/// Fails when the problem doesn't serialize.
pub(crate) fn invalid_query(error: &laravel::Error) -> laravel::Result<Response> {
    let mut problem = Problem::status(StatusCode::UNPROCESSABLE_ENTITY);
    problem.detail = Some(error.to_string());
    if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
        problem.errors = invalid
            .errors()
            .iter()
            .flat_map(|(key, messages)| {
                let parameter = match key.split_once('.') {
                    Some(("filters", name)) => format!("filter[{name}]"),
                    _ => key.clone(),
                };
                messages.iter().map(move |message| ProblemError {
                    detail: format!("`{parameter}`: {message}"),
                    pointer: None,
                })
            })
            .collect();
    }
    problem.into_response_with(&HeaderMap::new())
}

/// A `428`: the write needs the record's version (RFC 6585, section 3), which the client reads as
/// the record's `ETag` and sends in `If-Match`.
pub(crate) fn precondition_required() -> laravel::Error {
    laravel::abort_with(
        428,
        "Send the record's `ETag`, as reading it answers it, in `If-Match`, so that the write can't overwrite a \
         change you haven't read.",
    )
}

/// `error`, whose failure under the dotted `key` is one of the request as a whole, such as a create
/// that the resource refuses, as a general entry with no pointer.
pub(crate) fn general(key: &str, error: laravel::Error) -> laravel::Error {
    let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
        return error;
    };
    invalid
        .errors()
        .iter()
        .flat_map(|(name, messages)| {
            let name = match name == key {
                true => String::new(),
                false => name.clone(),
            };
            messages.iter().map(move |message| (name.clone(), message.clone()))
        })
        .fold(InvalidInput::new(), |general, (name, message)| {
            general.with(name, message)
        })
        .into()
}

/// The JSON Pointer (RFC 6901) of the input at the dotted `key`, such as `/items/0/name` for
/// `items.0.name`, with `~` and `/` escaped in each segment. None for an empty key, a failure of the
/// input as a whole.
pub(crate) fn pointer(key: &str) -> Option<String> {
    (!key.is_empty()).then(|| {
        key.split('.')
            .map(|segment| format!("/{}", segment.replace('~', "~0").replace('/', "~1")))
            .collect()
    })
}

/// `error`, whose failed inputs are under `base` of the request's body, as an action's are under
/// `input`, so that their pointers name them there.
pub(crate) fn under(base: &str, error: laravel::Error) -> laravel::Error {
    let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
        return error;
    };
    let nested = invalid
        .errors()
        .iter()
        .flat_map(|(key, messages)| {
            let key = match key.is_empty() {
                true => base.to_owned(),
                false => format!("{base}.{key}"),
            };
            messages.iter().map(move |message| (key.clone(), message.clone()))
        })
        .fold(InvalidInput::new(), |nested, (key, message)| nested.with(key, message));
    nested.into()
}

/// The paths that a panel's API answers under, whose errors are problems: `{panel}/api`, or with
/// tenants, the tenant's segment and its route prefix between the two.
#[derive(Debug, Clone)]
pub(crate) struct ApiPaths {
    panel: String,
    /// The route prefix before the tenant's segment, when the panel's tenants have one.
    prefix: Option<String>,
    has_tenant_segment: bool,
}

impl ApiPaths {
    pub(crate) fn new(panel: &str, prefix: Option<&str>, has_tenant_segment: bool) -> Self {
        Self {
            panel: panel.trim_end_matches('/').to_owned(),
            prefix: prefix.map(str::to_owned),
            has_tenant_segment,
        }
    }

    /// The paths of `panel`'s API: under its tenant's segment when its tenants have one, rather
    /// than a host of their own.
    pub(crate) fn of<U>(panel: &AnyPanel<U>) -> Self {
        let tenancy = &panel.tenancy;
        let has_tenant_segment = tenancy.is_enabled() && tenancy.domain.is_none();
        Self::new(&panel.path, tenancy.route_prefix.as_deref(), has_tenant_segment)
    }

    /// The path of the API that `path` is under, up to its `/api`, or none when it is none of the
    /// API's.
    pub(crate) fn resource<'a>(&self, path: &'a str) -> Option<&'a str> {
        let mut rest = path.strip_prefix(self.panel.as_str())?;
        if self.has_tenant_segment {
            if let Some(prefix) = &self.prefix {
                rest = rest.strip_prefix('/')?.strip_prefix(prefix.as_str())?;
            }
            let segment = rest.strip_prefix('/')?;
            rest = &segment[segment.find('/')?..];
        }
        let after = rest.strip_prefix("/api")?;
        (after.is_empty() || after.starts_with('/')).then(|| &path[..path.len() - after.len()])
    }

    /// Whether `path` is one of the API's.
    pub(crate) fn contains(&self, path: &str) -> bool {
        self.resource(path).is_some()
    }
}

/// The application's response to `error` for `request`, as a problem when the request is one of the
/// API's at `paths`.
pub(crate) fn respond(paths: &ApiPaths, response: Response, error: &laravel::Error, request: &Request) -> Response {
    if !paths.contains(request.path()) {
        return response;
    }
    match Problem::of(error, response.status()).into_response_with(response.headers()) {
        Ok(problem) => problem,
        Err(failed) => {
            laravel::report(failed);
            response
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_dotted_key_is_a_json_pointer_with_its_segments_escaped() {
        assert_eq!(pointer("title").as_deref(), Some("/title"));
        assert_eq!(pointer("items.0.name").as_deref(), Some("/items/0/name"));
        assert_eq!(pointer("a/b.c~d").as_deref(), Some("/a~1b/c~0d"));
        assert_eq!(pointer(""), None, "a failure of the input as a whole");
    }

    #[test]
    fn invalid_input_is_a_422_with_one_entry_per_failed_input() {
        let invalid = InvalidInput::new()
            .with("title", "The title field is required.")
            .with("title", "The title must be at least 3 characters.")
            .with("speakers.0.name", "The name field is required.")
            .with("", "The post can't be published without a cover.");
        let problem = Problem::of(&invalid.into(), StatusCode::FOUND);
        assert_eq!(
            serde_json::to_value(problem).unwrap(),
            json!({
                "title": "Unprocessable Entity",
                "status": 422,
                "detail": "The title field is required. (and 3 more errors)",
                "errors": [
                    { "detail": "The title field is required.", "pointer": "/title" },
                    { "detail": "The name field is required.", "pointer": "/speakers/0/name" },
                    { "detail": "The post can't be published without a cover." },
                ],
            })
        );
    }

    #[test]
    fn an_action_s_input_points_under_its_body_s_input() {
        let error = under(
            "input",
            InvalidInput::new().with("note", "The note field is required.").into(),
        );
        let problem = Problem::of(&error, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(problem.errors[0].pointer.as_deref(), Some("/input/note"));
    }

    #[test]
    fn a_stale_write_is_a_412_with_the_record_and_its_etag() {
        let response = precondition_failed(json!({ "title": "Rust" }), Some("\"abc\"")).unwrap();
        assert_eq!(response.status(), StatusCode::PRECONDITION_FAILED);
        assert_eq!(response.headers()[header::ETAG], "\"abc\"");
        assert_eq!(response.headers()[header::CONTENT_TYPE], CONTENT_TYPE);
        let required = Problem::of(&precondition_required(), StatusCode::PRECONDITION_REQUIRED);
        assert_eq!(
            (required.status, required.title.as_str()),
            (428, "Precondition Required")
        );
    }

    #[test]
    fn a_failure_of_the_whole_request_has_no_pointer() {
        let error = general(
            "values",
            InvalidInput::new()
                .with("values", "A record can't be created here.")
                .with("title", "The title field is required.")
                .into(),
        );
        let problem = Problem::of(&error, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(problem.errors.iter().any(|error| error.pointer.is_none()));
        assert!(
            problem
                .errors
                .iter()
                .any(|error| error.pointer.as_deref() == Some("/title"))
        );
    }

    #[test]
    fn a_client_error_tells_its_message_and_a_server_error_doesn_t() {
        let denied = Problem::of(
            &laravel::abort_with(403, "Only editors publish."),
            StatusCode::FORBIDDEN,
        );
        assert_eq!(
            (denied.title.as_str(), denied.detail.as_deref()),
            ("Forbidden", Some("Only editors publish."))
        );
        let missing = Problem::of(&laravel::abort(404), StatusCode::NOT_FOUND);
        assert_eq!(missing.detail, None, "a detail that repeats the title says nothing");
        let failed = Problem::of(
            &laravel::Error::msg("the database is down"),
            StatusCode::INTERNAL_SERVER_ERROR,
        );
        assert_eq!((failed.status, failed.detail), (500, None));
    }

    #[test]
    fn the_api_s_paths_are_under_the_panel_and_its_tenant() {
        let plain = ApiPaths::new("/admin", None, false);
        assert!(plain.contains("/admin/api"));
        assert!(plain.contains("/admin/api/posts/1"));
        assert!(!plain.contains("/admin/apis"));
        assert!(!plain.contains("/admin/posts"));
        assert!(!plain.contains("/write/api"));

        let tenants = ApiPaths::new("/admin", None, true);
        assert!(tenants.contains("/admin/forge/api/posts"));
        assert!(
            !tenants.contains("/admin/api/posts"),
            "a tenant panel's API is under a tenant"
        );
        assert!(!tenants.contains("/admin/forge/posts"));

        let prefixed = ApiPaths::new("/", Some("teams"), true);
        assert!(prefixed.contains("/teams/forge/api"));
        assert!(!prefixed.contains("/forge/api"));
        assert_eq!(
            prefixed.resource("/teams/api/api/posts"),
            Some("/teams/api/api"),
            "a tenant slugged `api`"
        );
    }
}
