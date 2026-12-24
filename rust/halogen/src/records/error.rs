use std::fmt;

use laravel::http::StatusCode;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

/// Why a call on [`UserRecords`](super::UserRecords) read or wrote nothing.
///
/// `?` in a handler turns it into the response that the panel's pages give: a `404`, a `403` with the
/// policy's message, a `422` with the messages by field, or a `409`.
// Not a `std::error::Error`: the framework converts every one of those with a status of its type's own, and `Failed`
// keeps the status that its error came with.
#[derive(Debug)]
#[non_exhaustive]
pub enum ResourceError {
    /// The record, the action or the operation doesn't exist, or the user doesn't reach it.
    NotFound,
    /// The policy refuses the user, with its message when it gives one.
    Forbidden(Option<String>),
    /// The values, the input or the query aren't valid, with the messages by field.
    Invalid(InvalidInput),
    /// The record changed since the version that the call carries.
    Stale(Box<StaleRecord>),
    /// The record's form is locked, or a hook or an action refuses the call, for this reason.
    Refused(String),
    /// Anything else, with its status: an action over its rate limit, a cursor that expired, an action
    /// that only the panel's pages can run, or a failure of the server.
    Failed(laravel::Error),
}

/// What [`ResourceError::Stale`] tells of the record that changed.
#[derive(Debug, Clone, PartialEq)]
pub struct StaleRecord {
    /// The version that the record has, which the next call carries.
    pub version: Option<Value>,
    /// After an update, what the record holds in the form's fields that the user reads.
    pub values: Option<Map<String, Value>>,
    message: String,
}

impl StaleRecord {
    pub(crate) fn new(message: impl Into<String>, version: Option<Value>) -> Self {
        Self {
            version,
            values: None,
            message: message.into(),
        }
    }

    pub(crate) fn holding(mut self, values: Map<String, Value>) -> Self {
        self.values = Some(values);
        self
    }

    // As an action's run refuses it.
    pub(crate) fn into_error(self) -> laravel::Error {
        laravel::Error::new(StatusCode::CONFLICT, self)
    }
}

impl fmt::Display for StaleRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for StaleRecord {}

impl fmt::Display for ResourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("Not Found"),
            Self::Forbidden(message) => f.write_str(message.as_deref().unwrap_or("Forbidden")),
            Self::Invalid(invalid) => invalid.fmt(f),
            Self::Stale(stale) => stale.fmt(f),
            Self::Refused(reason) => f.write_str(reason),
            Self::Failed(error) => error.fmt(f),
        }
    }
}

impl From<laravel::Error> for ResourceError {
    fn from(error: laravel::Error) -> Self {
        if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
            return Self::Invalid(invalid.clone());
        }
        if let Some(stale) = error.downcast_ref::<StaleRecord>() {
            return Self::Stale(Box::new(stale.clone()));
        }
        match error.status() {
            StatusCode::NOT_FOUND => Self::NotFound,
            status @ StatusCode::FORBIDDEN => {
                let message = laravel::errors::public_message(&error);
                Self::Forbidden(Some(message).filter(|message| Some(message.as_str()) != status.canonical_reason()))
            }
            StatusCode::CONFLICT => Self::Refused(laravel::errors::public_message(&error)),
            _ => Self::Failed(error),
        }
    }
}

impl From<InvalidInput> for ResourceError {
    fn from(invalid: InvalidInput) -> Self {
        Self::Invalid(invalid)
    }
}

impl From<ResourceError> for laravel::Error {
    fn from(error: ResourceError) -> Self {
        match error {
            ResourceError::NotFound => laravel::abort(404),
            ResourceError::Forbidden(None) => laravel::abort(403),
            ResourceError::Forbidden(Some(message)) => laravel::abort_with(403, message),
            ResourceError::Invalid(invalid) => invalid.into(),
            ResourceError::Stale(stale) => (*stale).into_error(),
            ResourceError::Refused(reason) => laravel::abort_with(409, reason),
            ResourceError::Failed(error) => error,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn round_trip(error: laravel::Error) -> laravel::Error {
        ResourceError::from(error).into()
    }

    // A refusal's message is the one that the application shows the public, which only an application knows.
    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("APP_DEBUG", "false")
            .create()
    }

    #[laravel::test(app = application)]
    async fn each_status_that_the_panels_paths_answer_has_its_error(_app: laravel::Application) {
        assert!(matches!(laravel::abort(404).into(), ResourceError::NotFound));
        assert!(matches!(laravel::abort(403).into(), ResourceError::Forbidden(None)));
        let denied = ResourceError::from(laravel::abort_with(403, "Unpublish the post first."));
        assert!(matches!(denied, ResourceError::Forbidden(Some(message)) if message == "Unpublish the post first."));
        let locked = ResourceError::from(laravel::abort_with(409, "The issue has been sent."));
        assert!(matches!(locked, ResourceError::Refused(reason) if reason == "The issue has been sent."));
        let invalid = ResourceError::from(laravel::Error::from(InvalidInput::new().with("title", "Required.")));
        assert!(matches!(invalid, ResourceError::Invalid(invalid) if invalid.errors().contains_key("title")));
    }

    #[laravel::test(app = application)]
    async fn a_stale_record_keeps_its_version_through_an_error_of_the_framework(_app: laravel::Application) {
        let stale = StaleRecord::new("The post has changed. Reload and try again.", Some(json!(3)));
        let error = stale.clone().into_error();
        assert_eq!(error.status(), 409);
        assert_eq!(
            laravel::errors::public_message(&error),
            "The post has changed. Reload and try again."
        );
        assert!(matches!(error.into(), ResourceError::Stale(found) if *found == stale));
    }

    #[laravel::test(app = application)]
    async fn an_error_answers_with_the_status_it_came_with(_app: laravel::Application) {
        for status in [403, 404, 406, 409, 410, 423, 429, 500] {
            assert_eq!(round_trip(laravel::abort(status)).status(), status);
        }
        let invalid = laravel::Error::from(InvalidInput::new().with("title", "Required."));
        assert_eq!(round_trip(invalid).status(), 422);
    }
}
