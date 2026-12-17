use rmcp::ErrorData;
use rmcp::handler::server::common::FromContextPart;
use rmcp::handler::server::tool::ToolCallContext;
use rmcp::model::{ClientCapabilities, InputResponses, JsonObject, ProtocolVersion};

use crate::ai::Tool;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Elicitation {
    Form,
    Url,
    None,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Round {
    pub(crate) input_responses: InputResponses,
    pub(crate) request_state: Option<String>,
    pub(crate) arguments: JsonObject,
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
    pub(crate) fn takes_input_requests(&self) -> bool {
        self.protocol.as_ref().is_some_and(|version| !version.has_initialize())
    }

    // MCP reads elicitation without a mode as forms alone.
    pub(crate) fn elicitation(&self) -> Elicitation {
        let Some(elicitation) = self.capabilities.as_ref().and_then(|caps| caps.elicitation.as_ref()) else {
            return Elicitation::None;
        };
        match (&elicitation.form, &elicitation.url) {
            (Some(_), _) | (None, None) => Elicitation::Form,
            (None, Some(_)) => Elicitation::Url,
        }
    }

    pub(crate) fn has_tasks(&self) -> bool {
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
