//! The Precognition protocol (D29) on the `store` and `update` routes of the resources and of their
//! relation managers, as `laravel-precognition` and Inertia's `useForm(..).withPrecognition(..)`
//! speak it.
//!
//! A request with `Precognition: true` runs the save as far as its validation, and stops before it
//! writes: it is authorized as the save is, by the policy and by the fields' `editable_for`, then
//! validated, against only the fields that `Precognition-Validate-Only` names when it is sent, and
//! their values decoded into their columns' types. It
//! answers `204` with `Precognition-Success: true` when they are valid, and otherwise as the save
//! would, such as `403`, or `422` with `{ message, errors }`. Every answer carries
//! `Precognition: true`, which the client requires. A wizard step's `after_validation` that changed
//! the form's state sends it in `Halogen-Form-State`, since a `204` has no body.

use std::error::Error;
use std::fmt;

use laravel::http::middleware::Throttle;
use laravel::http::{Middleware, Next, NoContent};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::{Deserialize, Serialize};

use crate::schema::FormStatePatch;

/// The header of a `204` that carries what a wizard step's `after_validation` changed, a
/// [`FormStatePatch`] as percent-encoded JSON.
pub(crate) const FORM_STATE_HEADER: &str = "halogen-form-state";

/// The key of the request's [`Precognition`] among the context's hidden values, and its throttle's
/// bucket.
const KEY: &str = "halogen.precognition";

/// How many Precognition requests one user may make a minute, across the panel's resources.
const PER_MINUTE: u32 = 60;

/// The throttle of the requests that a form sends as the user goes: its Precognition requests, and
/// its live fields' changes, which share one budget a user.
pub(crate) fn throttle() -> Throttle {
    Throttle::per_minute(PER_MINUTE).bucket(KEY)
}

/// Marks a Precognition request for the save that it reaches, and throttles it: a wizard's steps and
/// live validation send one as the user goes, which a save never does.
pub(crate) struct HandlePrecognitiveRequests;

impl Middleware for HandlePrecognitiveRequests {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if request.header("precognition") != Some("true") {
            return Ok(next.run(request).await);
        }
        let only = request.header("precognition-validate-only").map(|fields| {
            fields
                .split(',')
                .map(str::trim)
                .filter(|field| !field.is_empty())
                .map(str::to_owned)
                .collect()
        });
        laravel::context::add_hidden(KEY, Precognition { only });
        match throttle().handle(request, next).await {
            Ok(response) => Ok(response.with_header("precognition", "true")),
            Err(error) => Err(error.with_header("precognition", "true")),
        }
    }
}

/// The current request's Precognition, which the save's validation reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Precognition {
    /// The fields that `Precognition-Validate-Only` names: `None` validates every field.
    only: Option<Vec<String>>,
}

impl Precognition {
    /// The Precognition of the current request, when it is a Precognition request.
    pub(crate) fn current() -> Option<Self> {
        laravel::context::Context::current()?;
        laravel::context::get_hidden(KEY)
    }

    /// The fields that `Precognition-Validate-Only` names, when it is sent.
    pub(crate) fn only(&self) -> Option<&[String]> {
        self.only.as_deref()
    }

    /// Whether the request validates `field`.
    pub(crate) fn validates(&self, field: &str) -> bool {
        self.only
            .as_ref()
            .is_none_or(|only| only.iter().any(|name| name == field))
    }

    /// `result` with only the field errors of the fields that the request validates, such as
    /// `tags` and its items' `tags.0`. The other fields' errors are dropped, so that a step is valid
    /// while the steps after it are still blank.
    pub(crate) fn only_errors(&self, result: laravel::Result<()>) -> laravel::Result<()> {
        let Err(error) = result else {
            return Ok(());
        };
        let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
            return Err(error);
        };
        let mut errors = InvalidInput::new();
        for (path, messages) in invalid.errors() {
            let field = path.split_once('.').map_or(path.as_str(), |(field, _)| field);
            if self.validates(path) || self.validates(field) {
                for message in messages {
                    errors.add(path, message);
                }
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }

    /// Stops the save of a Precognition request, once its input is valid and before it writes, with
    /// the error that [`respond`] answers `204` to. Any other request goes on.
    pub(crate) fn stop() -> laravel::Result<()> {
        Self::stop_with(None)
    }

    /// [`stop`](Self::stop), with what a wizard step's `after_validation` changed of the form's
    /// state, which the `204` carries.
    pub(crate) fn stop_with(patch: Option<FormStatePatch>) -> laravel::Result<()> {
        match Self::current() {
            Some(_) => Err(laravel::Error::new(StatusCode::NO_CONTENT, Valid(patch))),
            None => Ok(()),
        }
    }
}

/// Runs `run` as a Precognition request would, authorized and validated without a write, for a
/// caller that checks a run before it asks the user to confirm it, as the MCP server does: `Ok` when
/// the run would go on, and its error otherwise.
pub(crate) async fn check<T>(run: impl Future<Output = laravel::Result<T>>) -> laravel::Result<()> {
    laravel::context::add_hidden(KEY, Precognition { only: None });
    let result = run.await;
    laravel::context::forget_hidden(KEY);
    match result {
        Err(error) if error.status() == StatusCode::NO_CONTENT => Ok(()),
        result => result.map(drop),
    }
}

/// The answer to a Precognition request whose save `result` is: `204` with
/// `Precognition-Success: true` when the save stopped valid, with the state that a step's
/// `after_validation` changed, and its error otherwise.
pub(crate) fn respond<T>(result: laravel::Result<T>) -> laravel::Result<Response> {
    match result {
        Err(error) => match error.downcast_ref::<Valid>() {
            Some(Valid(patch)) => {
                let response = NoContent.into_response().with_header("precognition-success", "true");
                match patch {
                    Some(patch) => {
                        let json = serde_json::to_string(patch)?;
                        let encoded = utf8_percent_encode(&json, NON_ALPHANUMERIC).to_string();
                        Ok(response.with_header(FORM_STATE_HEADER, encoded))
                    }
                    None => Ok(response),
                }
            }
            None => Err(error),
        },
        Ok(_) => Err(laravel::Error::msg(
            "a Precognition request's save wrote: the resource's write path must validate through `FormInput`",
        )),
    }
}

/// The input of a Precognition request is valid, so its save stops, with what a wizard step's
/// `after_validation` changed.
#[derive(Debug)]
struct Valid(Option<FormStatePatch>);

impl fmt::Display for Valid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the input is valid")
    }
}

impl Error for Valid {}

#[cfg(test)]
mod tests {
    use super::*;

    fn precognition(only: Option<&[&str]>) -> Precognition {
        Precognition {
            only: only.map(|only| only.iter().map(|field| (*field).to_owned()).collect()),
        }
    }

    fn errors(result: laravel::Result<()>) -> Vec<String> {
        let error = result.unwrap_err();
        let invalid = error.downcast_ref::<InvalidInput>().unwrap();
        invalid.errors().keys().cloned().collect()
    }

    #[test]
    fn only_the_named_fields_errors_are_kept() {
        let invalid = || -> laravel::Result<()> {
            Err(InvalidInput::new()
                .with("name", "The name field is required.")
                .with("tags.0", "The selected tag is invalid.")
                .with("email", "The email field is required.")
                .into())
        };
        let step = precognition(Some(&["name", "tags"]));
        assert_eq!(errors(step.only_errors(invalid())), ["name", "tags.0"]);
        assert!(precognition(Some(&["bio"])).only_errors(invalid()).is_ok());
        assert_eq!(
            errors(precognition(None).only_errors(invalid())),
            ["name", "tags.0", "email"]
        );
        assert_eq!(
            precognition(Some(&[]))
                .only_errors(Err(laravel::abort(403)))
                .unwrap_err()
                .status(),
            403
        );
    }

    #[test]
    fn a_save_that_stopped_valid_is_a_success() {
        let valid: laravel::Result<()> = Err(laravel::Error::new(StatusCode::NO_CONTENT, Valid(None)));
        let response = respond(valid).unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(response.headers()["precognition-success"], "true");
        assert!(!response.headers().contains_key(FORM_STATE_HEADER));
        assert_eq!(respond::<()>(Err(laravel::abort(403))).unwrap_err().status(), 403);
        assert_eq!(respond(Ok(())).unwrap_err().status(), 500);
    }

    #[test]
    fn a_steps_patch_travels_percent_encoded_in_its_header() {
        let mut patch = FormStatePatch::default();
        patch.state.insert("capacity".into(), serde_json::json!(120));
        patch.state.insert("note".into(), serde_json::json!("Bài viết, 50%"));
        let valid: laravel::Result<()> = Err(laravel::Error::new(StatusCode::NO_CONTENT, Valid(Some(patch.clone()))));
        let response = respond(valid).unwrap();
        let header = response.headers()[FORM_STATE_HEADER].to_str().unwrap().to_owned();
        assert!(
            header.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'%'),
            "{header}"
        );
        let decoded = percent_encoding::percent_decode_str(&header).decode_utf8().unwrap();
        assert_eq!(serde_json::from_str::<FormStatePatch>(&decoded).unwrap(), patch);
    }
}
