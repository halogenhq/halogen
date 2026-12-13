//! The user's confirmation of a client's call that can't be undone (D49): a delete, and an action
//! that is destructive or that the panel asks the user about. Its first call answers MCP's
//! `input_required` with a form elicitation, a message that names what changes and one boolean,
//! and a `requestState` encrypted with the application's key, bound to the panel, the tenant, the
//! user, the credential, the tool and a digest of its arguments, for five minutes. Only the retried
//! call with the same arguments and the user's `accept` runs, once, and every check of the run runs
//! again then. A client that takes no form gets a URL elicitation to the panel's own confirmation
//! modal (P8's deep link), where the action runs; a client with neither is refused, with that reason.

use laravel::cache;
use laravel::time::ToSpan;
use rmcp::model::{
    ElicitRequest, ElicitRequestParams, ElicitResult, ElicitationAction, ElicitationSchema, InputRequest,
    InputRequests, InputRequiredResult, JsonObject,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use super::context::Elicitation;
use super::tools::{Call, Failure, Tool, ToolError};
use crate::http::PanelUser;

/// How long the user has to answer, in seconds, and the retried call to come.
const LIFETIME_SECONDS: i64 = 300;

/// The key of the confirmation among the call's input requests and the client's answers.
const REQUEST: &str = "confirm";

/// The boolean of the form that the user ticks to confirm.
const FIELD: &str = "confirm";

/// What a confirmation's `requestState` holds, encrypted: the call that the user confirms, for whom,
/// and until when.
#[derive(Serialize, Deserialize)]
struct State {
    id: String,
    panel: String,
    tenant: Option<String>,
    user: Value,
    credential: String,
    tool: String,
    digest: String,
    elicitation: Mode,
    expires: i64,
}

/// The mode of the elicitation that the state answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Mode {
    Form,
    Url,
}

/// What a confirmation asks the user: what will change, in the request's locale, and the panel's
/// page whose modal confirms it, when the panel has one.
pub(super) struct Ask {
    pub(super) message: String,
    pub(super) deep_link: Option<String>,
}

/// Whether the user accepted the call of `tool` with `arguments` that the client retries: `true`
/// for an accepted state of the same call, `false` when the call holds none yet or the client sent
/// no answer, which asks again.
///
/// # Errors
///
/// A tool error `cancelled` when the user declined or cancelled, `invalid_confirmation` for a state
/// that is forged, expired, of another call or used before, and `confirm_in_panel` for the user's
/// `accept` of a URL elicitation, which the panel's own modal runs.
pub(super) async fn is_accepted<U: PanelUser>(
    call: &Call<'_, U>,
    tool: Tool,
    arguments: &JsonObject,
) -> Result<bool, Failure> {
    let Some(sealed) = call.round.request_state.as_deref() else {
        return Ok(false);
    };
    let state = laravel::crypt::decrypt::<State>(sealed)
        .ok()
        .filter(|state| state.binds(call, tool, arguments))
        .ok_or_else(invalid)?;
    let Some(answer) = call.round.input_responses.get(REQUEST) else {
        return Ok(false);
    };
    let answer: ElicitResult = serde_json::from_value(answer.clone()).map_err(|_| {
        ToolError::new(
            "invalid",
            "The answer to the confirmation isn't an elicitation's result.",
        )
    })?;
    let confirmed = answer.content.as_ref().and_then(|content| content.get(FIELD)) == Some(&Value::Bool(true));
    match (answer.action, state.elicitation) {
        (ElicitationAction::Accept, Mode::Url) => Err(ToolError::new(
            "confirm_in_panel",
            "The user confirms and runs this in the admin panel, which the link opened: it doesn't run from here.",
        )
        .into()),
        (ElicitationAction::Accept, Mode::Form) if confirmed => {
            let key = format!("halogen.mcp.confirmation:{}", state.id);
            match cache::add(&key, true, LIFETIME_SECONDS.seconds()).await? {
                true => Ok(true),
                false => Err(invalid()),
            }
        }
        _ => Err(ToolError::new("cancelled", "Cancelled by the user: nothing ran.").into()),
    }
}

/// The answer that asks the user to confirm the call of `tool` with `arguments`: a form elicitation
/// for a client that takes forms, a URL elicitation to `ask`'s deep link for one that takes URLs
/// alone, and otherwise a tool error that says why the call can't go on.
pub(super) fn ask<U: PanelUser>(call: &Call<'_, U>, tool: Tool, arguments: &JsonObject, ask: Ask) -> Failure {
    if !call.round.takes_input_requests() {
        return refused(
            "This call needs the user's confirmation, which a client asks for from MCP 2026-07-28 on: ask the user to \
             run it in the admin panel, or to update the client.",
        );
    }
    let (mode, params) = match (call.round.elicitation(), ask.deep_link) {
        (Elicitation::Form, _) => {
            let field = call.panel.trans("mcp.confirmation.field", &[]);
            let schema = ElicitationSchema::builder()
                .required_bool_with(FIELD, |schema| schema.title(field))
                .build_unchecked();
            (
                Mode::Form,
                ElicitRequestParams::FormElicitationParams {
                    meta: None,
                    message: ask.message,
                    requested_schema: schema,
                },
            )
        }
        (Elicitation::Url, Some(url)) => (
            Mode::Url,
            ElicitRequestParams::UrlElicitationParams {
                meta: None,
                message: call
                    .panel
                    .trans("mcp.confirmation.in_panel", &[("message", &ask.message)]),
                url,
                elicitation_id: String::new(),
            },
        ),
        (Elicitation::Url, None) => {
            return refused(
                "This call needs the user's confirmation, which the admin panel has no page to ask for and this client \
                 takes no form for: ask the user to run it in the panel.",
            );
        }
        (Elicitation::None, _) => {
            return refused(
                "This call needs the user's confirmation, and this client declares no elicitation to ask for it: ask \
                 the user to run it in the admin panel.",
            );
        }
    };
    let state = State {
        id: laravel::str::ulid().to_string(),
        panel: call.panel.path.to_string(),
        tenant: crate::tenancy::current_key(),
        user: serde_json::to_value(call.caller.user.auth_id()).unwrap_or(Value::Null),
        credential: call.caller.credential_key(),
        tool: tool.name().to_owned(),
        digest: digest(arguments),
        elicitation: mode,
        expires: now() + LIFETIME_SECONDS,
    };
    let sealed = match laravel::crypt::encrypt(&state) {
        Ok(sealed) => sealed,
        Err(error) => return Failure::Internal(error),
    };
    let requests = InputRequests::from([(
        REQUEST.to_owned(),
        InputRequest::Elicitation(ElicitRequest::new(params)),
    )]);
    Failure::InputRequired(Box::new(InputRequiredResult::new(Some(requests), Some(sealed))))
}

impl State {
    /// Whether the state confirms the call of `tool` with `arguments` by `call`'s caller, under the
    /// request's panel and tenant, and is still valid.
    fn binds<U: PanelUser>(&self, call: &Call<'_, U>, tool: Tool, arguments: &JsonObject) -> bool {
        self.panel == call.panel.path
            && self.tenant == crate::tenancy::current_key()
            && Some(&self.user) == serde_json::to_value(call.caller.user.auth_id()).ok().as_ref()
            && self.credential == call.caller.credential_key()
            && self.tool == tool.name()
            && self.digest == digest(arguments)
            && self.expires >= now()
    }
}

fn invalid() -> Failure {
    ToolError::new(
        "invalid_confirmation",
        "The confirmation is invalid, has expired, was used before or belongs to another call: call the tool again \
         without it.",
    )
    .into()
}

fn refused(message: &'static str) -> Failure {
    ToolError::new("confirmation_unavailable", message).into()
}

/// The SHA-256 of `arguments` as JSON with every object's keys in order, so that the same arguments
/// in another order are the same call.
fn digest(arguments: &JsonObject) -> String {
    let canonical = canonical(Value::Object(arguments.clone()));
    hex::encode(Sha256::digest(canonical.to_string().as_bytes()))
}

fn canonical(value: Value) -> Value {
    match value {
        Value::Object(object) => {
            let mut entries: Vec<(String, Value)> = object.into_iter().collect();
            entries.sort_by(|(a, _), (b, _)| a.cmp(b));
            Value::Object(
                entries
                    .into_iter()
                    .map(|(name, value)| (name, canonical(value)))
                    .collect::<Map<String, Value>>(),
            )
        }
        Value::Array(items) => Value::Array(items.into_iter().map(canonical).collect()),
        value => value,
    }
}

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn object(value: Value) -> JsonObject {
        match value {
            Value::Object(object) => object,
            _ => JsonObject::new(),
        }
    }

    #[test]
    fn the_same_arguments_in_another_order_are_the_same_call() {
        let one = object(json!({ "resource": "comments", "key": 7, "input": { "b": 1, "a": [{ "y": 1, "x": 2 }] } }));
        let other = object(json!({ "input": { "a": [{ "x": 2, "y": 1 }], "b": 1 }, "key": 7, "resource": "comments" }));
        assert_eq!(digest(&one), digest(&other));
        let changed =
            object(json!({ "resource": "comments", "key": 8, "input": { "b": 1, "a": [{ "y": 1, "x": 2 }] } }));
        assert_ne!(digest(&one), digest(&changed));
    }
}
