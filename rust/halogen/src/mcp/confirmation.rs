// A client that takes no form gets a URL elicitation to the panel's confirmation modal, and one that takes neither is
// refused (D49).

use std::pin::Pin;

use laravel::cache;
use laravel::time::ToSpan;
use rmcp::model::{
    ElicitRequest, ElicitRequestParams, ElicitResult, ElicitationAction, ElicitationSchema, InputRequest,
    InputRequests, InputRequiredResult, JsonObject,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::context::{Elicitation, Round};
use super::server::Caller;
use crate::PanelUser;
use crate::ai::Tool;
use crate::ai::tools::{Approval, Proposal, Refusal, ToolError};
use crate::hash::sha256_hex;
use crate::panel::AnyPanel;

const LIFETIME_SECONDS: i64 = 300;

const REQUEST: &str = "confirm";

const FIELD: &str = "confirm";

#[derive(Serialize, Deserialize)]
struct State {
    id: String,
    panel: String,
    tenant: Option<String>,
    user: Value,
    credential: String,
    tool: String,
    digest: String,
    // Whether the cache holds what the question was about. Halogen 0.5.0's didn't, and is asked again.
    #[serde(default)]
    is_held: bool,
    elicitation: Mode,
    expires: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Mode {
    Form,
    Url,
}

/// The user's yes to one call of a client, which the client brings back with its state.
pub(super) struct Confirmation<'a, U> {
    pub(super) panel: &'a AnyPanel<U>,
    pub(super) caller: &'a Caller<U>,
    pub(super) round: &'a Round,
    pub(super) tool: Tool,
}

impl<U: PanelUser> Approval for Confirmation<'_, U> {
    fn is_given(&self) -> Pin<Box<dyn Future<Output = Result<bool, Refusal>> + Send + '_>> {
        Box::pin(self.is_accepted())
    }
}

impl<U: PanelUser> Confirmation<'_, U> {
    fn state(&self) -> Option<State> {
        let sealed = self.round.request_state.as_deref()?;
        laravel::crypt::decrypt::<State>(sealed)
            .ok()
            .filter(|state| state.binds(self))
    }

    /// The arguments that the call runs with: `sent`, or those that the user was asked about.
    pub(super) async fn arguments(&self, sent: JsonObject) -> laravel::Result<JsonObject> {
        match self.state().filter(|state| state.is_held) {
            Some(state) => Ok(state.asked().await?.unwrap_or(sent)),
            None => Ok(sent),
        }
    }

    async fn is_accepted(&self) -> Result<bool, Refusal> {
        if self.round.request_state.is_none() {
            return Ok(false);
        }
        let state = self.state().ok_or_else(invalid)?;
        if !state.is_held {
            return Ok(false);
        }
        if state.asked().await?.is_none() {
            return Err(invalid());
        }
        let Some(answer) = self.round.input_responses.get(REQUEST) else {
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
                if cache::add(&key, true, LIFETIME_SECONDS.seconds()).await? {
                    Ok(true)
                } else {
                    Err(invalid())
                }
            }
            _ => Err(ToolError::new("cancelled", "Cancelled by the user: nothing ran.").into()),
        }
    }

    pub(super) async fn ask(&self, proposal: Proposal) -> Result<InputRequiredResult, Refusal> {
        if !self.round.takes_input_requests() {
            return Err(refused(
                "This call needs the user's confirmation, which a client asks for from MCP 2026-07-28 on: ask the user to \
                 run it in the admin panel, or to update the client.",
            ));
        }
        let (mode, params) = match (self.round.elicitation(), proposal.deep_link) {
            (Elicitation::Form, _) => {
                let field = self.panel.trans("mcp.confirmation.field", &[]);
                let schema = ElicitationSchema::builder()
                    .required_bool_with(FIELD, |schema| schema.title(field))
                    .build_unchecked();
                (
                    Mode::Form,
                    ElicitRequestParams::FormElicitationParams {
                        meta: None,
                        message: proposal.message,
                        requested_schema: schema,
                    },
                )
            }
            (Elicitation::Url, Some(url)) => (
                Mode::Url,
                ElicitRequestParams::UrlElicitationParams {
                    meta: None,
                    message: self
                        .panel
                        .trans("mcp.confirmation.in_panel", &[("message", &proposal.message)]),
                    url,
                    elicitation_id: String::new(),
                },
            ),
            (Elicitation::Url, None) => {
                return Err(refused(
                    "This call needs the user's confirmation, which the admin panel has no page to ask for and this client \
                     takes no form for: ask the user to run it in the panel.",
                ));
            }
            (Elicitation::None, _) => {
                return Err(refused(
                    "This call needs the user's confirmation, and this client declares no elicitation to ask for it: ask \
                     the user to run it in the admin panel.",
                ));
            }
        };
        let mut frozen = self.round.arguments.clone();
        proposal.writes.freeze(self.tool, &mut frozen);
        let state = State {
            id: laravel::str::ulid().to_string(),
            panel: self.panel.path.to_string(),
            tenant: crate::tenancy::current_key(),
            user: serde_json::to_value(self.caller.ai.user.auth_id()).unwrap_or(Value::Null),
            credential: self.caller.ai.credential_key(),
            tool: self.tool.name().to_owned(),
            digest: digest(&self.round.arguments),
            is_held: true,
            elicitation: mode,
            expires: now() + LIFETIME_SECONDS,
        };
        cache::put(&state.arguments_key(), frozen, LIFETIME_SECONDS.seconds()).await?;
        let sealed = laravel::crypt::encrypt(&state).map_err(Refusal::Internal)?;
        let requests = InputRequests::from([(
            REQUEST.to_owned(),
            InputRequest::Elicitation(ElicitRequest::new(params)),
        )]);
        Ok(InputRequiredResult::new(Some(requests), Some(sealed)))
    }
}

impl State {
    fn arguments_key(&self) -> String {
        format!("halogen.mcp.confirmation:{}:arguments", self.id)
    }

    // The call as the user was asked about it: on the records and at the version that the question named, which may be
    // larger than what a client may send back.
    async fn asked(&self) -> laravel::Result<Option<JsonObject>> {
        cache::get(&self.arguments_key()).await
    }

    fn binds<U: PanelUser>(&self, call: &Confirmation<'_, U>) -> bool {
        self.panel == call.panel.path
            && self.tenant == crate::tenancy::current_key()
            && Some(&self.user) == serde_json::to_value(call.caller.ai.user.auth_id()).ok().as_ref()
            && self.credential == call.caller.ai.credential_key()
            && self.tool == call.tool.name()
            && self.digest == digest(&call.round.arguments)
            && self.expires >= now()
    }
}

fn invalid() -> Refusal {
    ToolError::new(
        "invalid_confirmation",
        "The confirmation is invalid, has expired, was used before or belongs to another call: call the tool again \
         without it.",
    )
    .into()
}

fn refused(message: &'static str) -> Refusal {
    ToolError::new("confirmation_unavailable", message).into()
}

// Keys in order, so that the same arguments in another order are the same call.
fn digest(arguments: &JsonObject) -> String {
    let mut canonical = Value::Object(arguments.clone());
    canonical.sort_all_objects();
    sha256_hex(canonical.to_string())
}

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

#[cfg(test)]
mod tests {
    use rmcp::object;

    use super::*;

    #[test]
    fn the_same_arguments_in_another_order_are_the_same_call() {
        let one = object!({ "resource": "comments", "key": 7, "input": { "b": 1, "a": [{ "y": 1, "x": 2 }] } });
        let other = object!({ "input": { "a": [{ "x": 2, "y": 1 }], "b": 1 }, "key": 7, "resource": "comments" });
        assert_eq!(digest(&one), digest(&other));
        let changed = object!({ "resource": "comments", "key": 8, "input": { "b": 1, "a": [{ "y": 1, "x": 2 }] } });
        assert_ne!(digest(&one), digest(&changed));
    }
}
