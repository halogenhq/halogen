//! The samples of docs/ai-and-api/assistant.md.

pub mod turn_on {
    use halogen::Panel;
    use halogen::assistant::Assistant;

    use crate::models::{Conversation, User};

    //#region integrations/assistant/turn-on
    pub fn panel(panel: Panel<User>) -> Panel<User> {
        panel.conversations::<Conversation>().assistant(
            Assistant::new()
                .description("Ask about the orders, the customers and the catalog.")
                .suggestions(["Which orders wait to ship?", "Which products run low?"])
                .instructions(
                    "An order ships once it is paid. A product runs low under ten units \
                     in stock.",
                ),
        )
    }
    //#endregion integrations/assistant/turn-on
}

pub mod visible_for {
    use halogen::assistant::Assistant;

    use crate::models::User;

    //#region integrations/assistant/visible-for
    /// The admins ask the assistant, and the rest of the team works in the panel's pages.
    fn use_assistant(user: &User) -> bool {
        user.is_admin()
    }

    pub fn assistant() -> Assistant<User> {
        Assistant::new().visible_for(use_assistant)
    }
    //#endregion integrations/assistant/visible-for
}

pub mod suggestions_with {
    use halogen::assistant::Assistant;

    use crate::models::User;

    //#region integrations/assistant/suggestions-with
    pub fn assistant() -> Assistant<User> {
        Assistant::new().suggestions_with(|user: &User| {
            if user.is_admin() {
                ["How did sales go this week?", "Which products run low?"]
            } else {
                ["Which orders wait to ship?", "What did we ship today?"]
            }
        })
    }
    //#endregion integrations/assistant/suggestions-with
}

pub mod key_bindings {
    use crate::models::User;

    //#region integrations/assistant/key-bindings
    use halogen::assistant::Assistant;
    use halogen::{Key, KeyBinding};

    pub fn assistant() -> Assistant<User> {
        Assistant::new().key_bindings([KeyBinding::primary(Key::I)])
    }
    //#endregion integrations/assistant/key-bindings
}

pub mod limits {
    //#region integrations/assistant/limits
    use halogen::assistant::Assistant;
    use laravel::rate_limit::Limit;
    use laravel::time::ToSpan;

    use crate::models::User;

    pub fn assistant() -> Assistant<User> {
        Assistant::new()
            .rate_limit(Limit::per_minute(5))
            .daily_token_budget(200_000)
            .max_steps(6)
            .retention(30.days())
    }
    //#endregion integrations/assistant/limits
}

pub mod gateway {
    //#region integrations/assistant/gateway
    use halogen::assistant::Assistant;
    use laravel::config::ai::Anthropic;

    use crate::models::User;

    pub fn assistant(key: &str) -> Assistant<User> {
        Assistant::new().provider(
            Anthropic::with_api_key(key)
                .base_url("https://ai-gateway.example.com/v1")
                .default_model("claude-sonnet-5-5"),
        )
    }
    //#endregion integrations/assistant/gateway
}

pub mod compatible_endpoint {
    //#region integrations/assistant/providers-compatible-endpoint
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
    //#endregion integrations/assistant/providers-compatible-endpoint
}

pub mod provider_for_each_user {
    //#region integrations/assistant/providers-provider-for-each-user
    use halogen::assistant::{Assistant, Settings};
    use laravel::ai::ProviderTarget;
    use laravel::config::ai::OpenAiCompatible;

    use crate::models::User;

    /// The admins use the provider in the environment. The rest of the team uses the
    /// store's own server, so their questions stay in the building.
    pub fn assistant() -> Assistant<User> {
        Assistant::new().provider_with(async |user: &User| {
            if user.is_admin() {
                let config = laravel::config();
                return config
                    .section::<Settings>()
                    .provider()
                    .map_err(laravel::Error::msg)?
                    .ok_or_else(|| laravel::Error::msg("Set AI_PROVIDER."));
            }
            let ollama = OpenAiCompatible::new("http://ollama.internal:11434/v1")
                .default_model("llama3.3");
            Ok(ProviderTarget::from(ollama))
        })
    }
    //#endregion integrations/assistant/providers-provider-for-each-user
}

pub mod paused {
    //#region integrations/assistant/providers-provider-of-your-own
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
    //#endregion integrations/assistant/providers-provider-of-your-own
}
