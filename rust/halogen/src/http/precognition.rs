// A `204` has no body, so a wizard step's changed state goes in `Halogen-Form-State`.

use std::error::Error;
use std::fmt;

use laravel::http::header::VARY;
use laravel::http::middleware::Throttle;
use laravel::http::{HeaderValue, Middleware, Next, NoContent};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::{Deserialize, Serialize};

use crate::schema::FormStatePatch;

pub(crate) const FORM_STATE_HEADER: &str = "halogen-form-state";

const KEY: &str = "halogen.precognition";

const PER_MINUTE: u32 = 60;

pub(crate) fn throttle() -> Throttle {
    Throttle::per_minute(PER_MINUTE).bucket(KEY)
}

// A panel validates in its handlers' write path, which Laravel's `.precognitive()` answers before. So no route of a panel
// is marked with it, and the header stops here, since Laravel answers a `400` where it reaches an unmarked route.
pub(crate) struct HandlePrecognitiveRequests;

impl Middleware for HandlePrecognitiveRequests {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let mut request = request;
            if !request.is_attempting_precognition() {
                return Ok(vary(next.run(request).await));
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
            request.headers_mut().remove("precognition");
            match throttle().handle(request, next).await {
                Ok(response) => Ok(vary(response.with_header("precognition", "true"))),
                Err(error) => Err(error
                    .with_header("precognition", "true")
                    .with_header(VARY, PRECOGNITION)),
            }
        })
    }
}

const PRECOGNITION: &str = "Precognition";

fn vary(mut response: Response) -> Response {
    response
        .headers_mut()
        .append(VARY, HeaderValue::from_static(PRECOGNITION));
    response
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Precognition {
    only: Option<Vec<String>>,
}

impl Precognition {
    // A check of the fields `only` alone, as the request of a form's live validation asks.
    pub(crate) fn of_fields(only: Vec<String>) -> Self {
        Self { only: Some(only) }
    }

    // A check of every field.
    pub(crate) fn whole() -> Self {
        Self { only: None }
    }

    // What the request's Precognition headers ask, which the middleware lifted onto its context, for its handler to put
    // in the write or the run that it makes of the request.
    pub(crate) fn current() -> Option<Self> {
        laravel::context::Context::current()?;
        laravel::context::get_hidden(KEY)
    }

    pub(crate) fn only(&self) -> Option<&[String]> {
        self.only.as_deref()
    }

    // A name covers itself and what is under it: `members` covers `members.0.name`.
    pub(crate) fn covers(&self, path: &str) -> bool {
        self.only
            .as_ref()
            .is_none_or(|only| only.iter().any(|name| is_at_or_under(path, name)))
    }

    // Whether the request asks about the field or about a field of its items.
    pub(crate) fn validates(&self, field: &str) -> bool {
        self.covers(field)
            || self
                .only
                .as_ref()
                .is_some_and(|only| only.iter().any(|name| is_at_or_under(name, field)))
    }

    // `result` with the errors that `check`, if a Precognition request sends one, asks about.
    pub(crate) fn asked(check: Option<&Self>, result: laravel::Result<()>) -> laravel::Result<()> {
        match check {
            Some(precognition) => precognition.only_errors(result),
            None => result,
        }
    }

    // The other fields' errors are dropped, so that a step is valid while the steps after it are still blank.
    pub(crate) fn only_errors(&self, result: laravel::Result<()>) -> laravel::Result<()> {
        let Err(error) = result else {
            return Ok(());
        };
        let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
            return Err(error);
        };
        let mut errors = InvalidInput::new();
        for (path, messages) in invalid.errors() {
            if self.covers(path) {
                for message in messages {
                    errors.add(path, message);
                }
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }

    pub(crate) fn stop(check: Option<&Self>) -> laravel::Result<()> {
        Self::stop_with(check, None)
    }

    pub(crate) fn stop_with(check: Option<&Self>, patch: Option<FormStatePatch>) -> laravel::Result<()> {
        match check {
            Some(_) => Err(laravel::Error::new(StatusCode::NO_CONTENT, Valid(patch))),
            None => Ok(()),
        }
    }
}

fn is_at_or_under(path: &str, parent: &str) -> bool {
    path.strip_prefix(parent)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

// For a caller that checks a run before it asks the user to confirm it, as the MCP server does.
pub(crate) async fn check<T>(run: impl Future<Output = laravel::Result<T>>) -> laravel::Result<()> {
    laravel::context::add_hidden(KEY, Precognition::whole());
    let result = run.await;
    laravel::context::forget_hidden(KEY);
    match result {
        Err(error) if error.status() == StatusCode::NO_CONTENT => Ok(()),
        result => result.map(drop),
    }
}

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
    fn a_name_in_a_lists_item_keeps_what_is_under_it_alone() {
        let invalid = || -> laravel::Result<()> {
            Err(InvalidInput::new()
                .with("members", "The members field must have at least 3 items.")
                .with("members.0.name", "The name field is required.")
                .with("members.1.name", "The name field is required.")
                .with("members.1.tags.0", "The selected tag is invalid.")
                .into())
        };
        for (only, kept) in [
            ("members.1.name", vec!["members.1.name"]),
            ("members.1.tags", vec!["members.1.tags.0"]),
        ] {
            let request = precognition(Some(&[only]));
            assert_eq!(errors(request.only_errors(invalid())), kept);
            assert!(request.validates("members"), "{only} runs its list's rules");
        }
        assert!(precognition(Some(&["members.10"])).only_errors(invalid()).is_ok());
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
