//! The samples of docs/rust/integrations/providers.md.

pub mod compatible_endpoint {
    //#region integrations/providers/compatible-endpoint
    use halogen::assistant::{Assistant, OpenAiCompatible};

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
    use halogen::assistant::{
        Anthropic, Assistant, BoxTextProvider, OpenAiCompatible, Settings,
    };

    use crate::models::User;

    /// Answers the admins with Anthropic, and the rest of the team with the store's own
    /// Ollama server, so that their questions stay in the building.
    pub fn assistant() -> Assistant<User> {
        Assistant::new().provider_with(async |user: &User| {
            if !user.is_admin() {
                let ollama = OpenAiCompatible::new("http://ollama.internal:11434/v1")
                    .default_model("llama3.3");
                return Ok(BoxTextProvider::new(ollama));
            }
            let key = laravel::config()
                .section::<Settings>()
                .anthropic_api_key
                .clone()
                .ok_or_else(|| laravel::Error::msg("ANTHROPIC_API_KEY isn't set"))?;
            Ok(BoxTextProvider::new(Anthropic::with_api_key(key)))
        })
    }
    //#endregion integrations/providers/provider-for-each-user
}

pub mod metered {
    //#region integrations/providers/metered-provider
    use std::future::Future;

    use halogen::assistant::{
        Anthropic, Assistant, StepEvent, StepRequest, StepStream, TextProvider,
    };
    use laravel::stream::TryStreamExt;

    use crate::models::User;

    /// The provider that it wraps, which logs the tokens of each step as it ends.
    pub struct Metered<P>(pub P);

    impl<P: TextProvider> TextProvider for Metered<P> {
        fn stream_step(
            &self,
            request: &StepRequest,
        ) -> impl Future<Output = laravel::Result<StepStream>> + Send {
            let step = self.0.stream_step(request);
            async move {
                let events = step.await?.inspect_ok(|event| {
                    if let StepEvent::Finish(step) = event {
                        let usage = step.usage;
                        tracing::info!(
                            input = usage.input_tokens,
                            output = usage.output_tokens,
                            "assistant step"
                        );
                    }
                });
                Ok(Box::pin(events) as StepStream)
            }
        }
    }

    pub fn assistant(anthropic_key: &str) -> Assistant<User> {
        Assistant::new().provider(Metered(Anthropic::with_api_key(anthropic_key)))
    }
    //#endregion integrations/providers/metered-provider
}
