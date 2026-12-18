//! The samples of docs/rust/integrations/providers.md.

pub mod compatible_endpoint {
    //#region integrations/providers/compatible-endpoint
    use halogen::assistant::Assistant;
    use laravel::config::ai::OpenAiCompatible;

    use crate::models::User;

    /// Answers on Groq's endpoint, under the key that the app keeps for it.
    pub fn assistant(groq_key: &str) -> Assistant<User> {
        Assistant::new().provider(
            OpenAiCompatible::new("https://api.groq.com/openai/v1")
                .api_key(groq_key)
                .default_model("openai/gpt-oss-120b"),
        )
    }
    //#endregion integrations/providers/compatible-endpoint
}

pub mod provider_for_each_user {
    //#region integrations/providers/provider-for-each-user
    use halogen::assistant::{Assistant, Settings};
    use laravel::ai::ProviderTarget;
    use laravel::config::ai::{Anthropic, OpenAiCompatible};

    use crate::models::User;

    /// Answers the admins with Anthropic, and the rest of the team with the store's own
    /// Ollama server, so that their questions stay in the building.
    pub fn assistant() -> Assistant<User> {
        Assistant::new().provider_with(async |user: &User| {
            if !user.is_admin() {
                let ollama = OpenAiCompatible::new("http://ollama.internal:11434/v1")
                    .default_model("llama3.3");
                return Ok(ProviderTarget::from(ollama));
            }
            let key = laravel::config()
                .section::<Settings>()
                .anthropic_api_key
                .clone()
                .ok_or_else(|| laravel::Error::msg("ANTHROPIC_API_KEY isn't set"))?;
            Ok(ProviderTarget::from(Anthropic::with_api_key(key)))
        })
    }
    //#endregion integrations/providers/provider-for-each-user
}

pub mod paused {
    //#region integrations/providers/provider-of-your-own
    use std::future::Future;

    use halogen::assistant::Assistant;
    use laravel::ai::{
        StepEvent, StepRequest, StepResponse, StepStream, TextProvider, custom_provider,
    };

    use crate::models::User;

    /// Answers every message with a notice while the store renews its contract with
    /// its AI provider.
    pub struct Paused;

    impl TextProvider for Paused {
        fn stream_step(
            &self,
            _request: &StepRequest,
        ) -> impl Future<Output = laravel::Result<StepStream>> + Send {
            let notice = "The assistant is paused until Monday.".to_owned();
            let events = [
                StepEvent::TextDelta {
                    id: "notice".to_owned(),
                    delta: notice.clone(),
                },
                StepEvent::Finish(StepResponse {
                    text: notice,
                    ..StepResponse::default()
                }),
            ];
            async move {
                Ok(
                    Box::pin(laravel::stream::iter(events.map(Ok::<_, laravel::Error>)))
                        as StepStream,
                )
            }
        }
    }

    pub fn assistant() -> Assistant<User> {
        Assistant::new().provider(custom_provider(Paused))
    }
    //#endregion integrations/providers/provider-of-your-own
}
