//! What a client's call carries besides its tool's arguments: the protocol version and the
//! capabilities that it declares on this request, and in a retried call of MCP's multi round-trip
//! requests (MRTR), its answers to the input that the server asked for and the state that it echoes.

use rmcp::ErrorData;
use rmcp::handler::server::common::FromContextPart;
use rmcp::handler::server::tool::ToolCallContext;
use rmcp::model::{ClientCapabilities, InputResponses, JsonObject, ProtocolVersion};

use super::Tool;

/// How a client lets its user answer the server: a form that it shows, or a URL that it opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Elicitation {
    Form,
    Url,
    None,
}

/// One round of a tool call, as the client sent it.
#[derive(Debug, Clone, Default)]
pub(super) struct Round {
    /// The client's answers to the server's input requests, by their keys.
    pub(super) input_responses: InputResponses,
    /// The state that the server's earlier round asked the client to echo, unchanged.
    pub(super) request_state: Option<String>,
    pub(super) arguments: JsonObject,
    capabilities: Option<ClientCapabilities>,
    protocol: Option<ProtocolVersion>,
}

impl<S> FromContextPart<ToolCallContext<'_, S>> for Round {
    fn from_context_part(context: &mut ToolCallContext<'_, S>) -> Result<Self, ErrorData> {
        // Confirmation binds the exact input before Parameters applies defaults.
        let arguments = match Tool::named(context.name()) {
            Some(Tool::DeleteRecord | Tool::RunAction) => context.arguments.clone().unwrap_or_default(),
            _ => JsonObject::new(),
        };
        Ok(Self {
            input_responses: context.input_responses.take().unwrap_or_default(),
            request_state: context.request_state.take(),
            arguments,
            capabilities: context.request_context.client_capabilities(),
            protocol: context.request_context.protocol_version(),
        })
    }
}

impl Round {
    /// Whether the client speaks a protocol version that asks for input within a call, MCP
    /// 2026-07-28's, from which the SDK answers an older client's input request with an error.
    pub(super) fn takes_input_requests(&self) -> bool {
        self.protocol.as_ref().is_some_and(|version| !version.has_initialize())
    }

    /// How the client lets its user answer: a form when it declares form elicitation, or
    /// elicitation without a mode, which MCP reads as forms alone; a URL when it declares URL
    /// elicitation alone; and none otherwise.
    pub(super) fn elicitation(&self) -> Elicitation {
        let Some(elicitation) = self.capabilities.as_ref().and_then(|caps| caps.elicitation.as_ref()) else {
            return Elicitation::None;
        };
        match (&elicitation.form, &elicitation.url) {
            (Some(_), _) | (None, None) => Elicitation::Form,
            (None, Some(_)) => Elicitation::Url,
        }
    }

    /// Whether the client declares MCP's tasks extension on this request, which lets a call answer
    /// with a task that it polls.
    pub(super) fn has_tasks(&self) -> bool {
        self.capabilities
            .as_ref()
            .is_some_and(ClientCapabilities::supports_tasks)
    }
}

#[cfg(test)]
mod tests {
    use rmcp::model::{ElicitationCapability, FormElicitationCapability, UrlElicitationCapability};

    use super::*;

    fn round(elicitation: Option<ElicitationCapability>) -> Round {
        let mut capabilities = ClientCapabilities::default();
        capabilities.elicitation = elicitation;
        Round {
            capabilities: Some(capabilities),
            protocol: Some(ProtocolVersion::V_2026_07_28),
            ..Round::default()
        }
    }

    #[test]
    fn a_client_answers_by_the_mode_that_it_declares() {
        assert_eq!(round(None).elicitation(), Elicitation::None);
        assert_eq!(
            round(Some(ElicitationCapability::new())).elicitation(),
            Elicitation::Form
        );
        let form = ElicitationCapability::new().with_form(FormElicitationCapability::new());
        assert_eq!(round(Some(form)).elicitation(), Elicitation::Form);
        let url = ElicitationCapability::new().with_url(UrlElicitationCapability::new());
        assert_eq!(round(Some(url)).elicitation(), Elicitation::Url);
    }

    #[test]
    fn only_a_client_of_mcp_2026_07_28_takes_input_requests() {
        assert!(round(None).takes_input_requests());
        let legacy = Round {
            protocol: Some(ProtocolVersion::V_2025_11_25),
            ..Round::default()
        };
        assert!(!legacy.takes_input_requests());
        assert!(!Round::default().takes_input_requests());
    }
}
