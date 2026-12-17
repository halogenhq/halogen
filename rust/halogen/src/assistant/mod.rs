//! The panel's assistant (P56): an AI that acts as the signed-in user, through the panel's own reads,
//! writes and actions, and asks before each write. [`Panel::assistant`](crate::Panel::assistant)
//! turns it on, and [`Panel::conversations`](crate::Panel::conversations) keeps what each user asked.

mod calls;
pub(crate) mod conversation;
mod provider;
mod providers;
mod run;
mod settings;
mod steps;
mod store;
mod stream;
mod transcript;

use std::fmt;
use std::future::Future;
use std::sync::Arc;

use laravel::auth::Ability;
use laravel::rate_limit::Limit;
use laravel::time::{ToSpan, ZonedDateTimeArithmetic};

pub use self::provider::{
    BoxTextProvider, ContentPart, FinishReason, Message, ReplayBlock, Role, StepEvent, StepRequest, StepResponse,
    StepStream, TextProvider, ToolCall, ToolDefinition, ToolResult, Usage,
};
pub use self::providers::{Anthropic, OpenAi, OpenAiCompatible};
pub use self::settings::Settings;
pub use self::store::{
    ConversationCursor, ConversationRow, ConversationStore, MessageRow, NewConversation, NewMessage,
};
pub(crate) use self::store::{Conversations, of};
use crate::action::ActionName;
use crate::i18n::Label;
use crate::resource::{BoxAbility, BoxFuture};
use crate::schema::{AssistantPanel, Key, KeyBinding};

/// The panel's assistant: who may open it, and what an empty conversation offers.
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel)
///     .conversations::<Conversation>()
///     .assistant(
///         Assistant::new()
///             .visible_for(AdminPolicy::use_assistant)
///             .suggestions(["What waits for a review?", "How did publishing go this quarter?"]),
///     )
/// ```
pub struct Assistant<U> {
    visible_for: Option<BoxAbility<U>>,
    description: Option<Label>,
    suggestions: Vec<Label>,
    key_bindings: Vec<KeyBinding>,
    provider: Option<Source<U>>,
    pub(crate) instructions: Option<String>,
    pub(crate) actions: Vec<&'static str>,
    pub(crate) rate_limit: Limit,
    pub(crate) daily_token_budget: u64,
    pub(crate) retention: ZonedDateTimeArithmetic,
    pub(crate) max_steps: u32,
}

type BoxProviderWith<U> = Arc<dyn for<'a> Fn(&'a U) -> BoxFuture<'a, BoxTextProvider> + Send + Sync>;

enum Source<U> {
    Fixed(BoxTextProvider),
    PerUser(BoxProviderWith<U>),
}

impl<U> Clone for Source<U> {
    fn clone(&self) -> Self {
        match self {
            Self::Fixed(provider) => Self::Fixed(provider.clone()),
            Self::PerUser(provider) => Self::PerUser(Arc::clone(provider)),
        }
    }
}

/// A callback that gives a user's provider: an `async fn` or an async closure that takes the user and
/// returns a [`TextProvider`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a callback that gives a `{U}`'s provider",
    label = "expected an async closure or function that takes `&{U}`",
    note = "write it as `async |user: &{U}| Ok(Anthropic::with_api_key(..))`; its future must be `Send`"
)]
pub trait ProviderWith<'a, U: 'a>: Fn(&'a U) -> Self::Future {
    /// The provider that it gives.
    type Provider: TextProvider;
    /// The callback's future.
    type Future: Future<Output = laravel::Result<Self::Provider>> + Send + 'a;
}

impl<'a, U: 'a, F, Fut, P> ProviderWith<'a, U> for F
where
    F: Fn(&'a U) -> Fut,
    Fut: Future<Output = laravel::Result<P>> + Send + 'a,
    P: TextProvider,
{
    type Provider = P;
    type Future = Fut;
}

/// The most suggestions that an empty conversation shows.
const MAX_SUGGESTIONS: usize = 6;
/// The steps of a run unless set, and the most that `max_steps` allows.
const MAX_STEPS: u32 = 10;
const MOST_STEPS: u32 = 50;

impl<U: Send + Sync + 'static> Assistant<U> {
    /// An assistant that every user whom the panel admits may open, with `mod+j` as its shortcut.
    pub fn new() -> Self {
        Self {
            visible_for: None,
            description: None,
            suggestions: Vec::new(),
            key_bindings: vec![KeyBinding::primary(Key::J)],
            provider: None,
            instructions: None,
            actions: Vec::new(),
            rate_limit: Limit::per_minute(10),
            daily_token_budget: 1_000_000,
            retention: 90.days().into(),
            max_steps: MAX_STEPS,
        }
    }

    /// Opens the assistant to the users whom `ability`, a policy method without a record such as
    /// `AdminPolicy::use_assistant`, allows.
    #[must_use]
    pub fn visible_for<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        self.visible_for = Some(BoxAbility::new(ability));
        self
    }

    /// A line under the heading of an empty conversation.
    #[must_use]
    pub fn description(mut self, description: impl Into<Label>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The questions that an empty conversation offers to start with, six at most.
    #[must_use]
    pub fn suggestions<I>(mut self, suggestions: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Label>,
    {
        self.suggestions = suggestions.into_iter().map(Into::into).collect();
        self
    }

    /// The shortcuts that open the assistant, in place of `mod+j`.
    #[must_use]
    pub fn key_bindings(mut self, bindings: impl IntoIterator<Item = KeyBinding>) -> Self {
        self.key_bindings = bindings.into_iter().collect();
        self
    }

    /// What the model reads about the application before each conversation, after Halogen's own
    /// instructions, such as how a post moves through review. A tool result stays data, whatever
    /// these say.
    #[must_use]
    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// Lets the assistant propose the action `A` that the panel adds with
    /// [`Panel::action`](crate::Panel::action), or the one of a page's header, through `run-action`
    /// with no resource, under the page's access check and the action's own. The panel fails to boot
    /// when neither has `A`, or when several places do.
    #[must_use]
    pub fn action<A: ActionName>(mut self) -> Self {
        if !self.actions.contains(&A::NAME) {
            self.actions.push(A::NAME);
        }
        self
    }

    /// The messages that each user may send, across their conversations in the panel, 10 a minute
    /// unless set. A message over it is a `429` that says when to send again.
    #[must_use]
    pub fn rate_limit(mut self, limit: Limit) -> Self {
        self.rate_limit = limit;
        self
    }

    /// The tokens that the provider may read and write for each user in a day, from midnight UTC,
    /// 1,000,000 unless set. A message once they're spent is a `429` until the next day, and a run
    /// that spends them ends before its next step.
    #[must_use]
    pub fn daily_token_budget(mut self, tokens: u64) -> Self {
        self.daily_token_budget = tokens;
        self
    }

    /// How long a conversation stays after its last message, 90 days unless set, before
    /// `halogen:prune` deletes it.
    #[must_use]
    pub fn retention(mut self, retention: impl Into<ZonedDateTimeArithmetic>) -> Self {
        self.retention = retention.into();
        self
    }

    /// The calls of the model that one answer makes at most, 10 unless set: a run that reaches them
    /// ends, with what it wrote.
    #[must_use]
    pub fn max_steps(mut self, steps: u32) -> Self {
        self.max_steps = steps;
        self
    }

    /// Answers with `provider` in place of the one that the environment names, such as an endpoint
    /// that `AI_PROVIDER` doesn't list:
    ///
    /// ```ignore
    /// assistant.provider(OpenAiCompatible::new("https://api.groq.com/openai/v1").api_key(key).default_model("openai/gpt-oss-120b"))
    /// ```
    #[must_use]
    pub fn provider(mut self, provider: impl TextProvider) -> Self {
        self.provider = Some(Source::Fixed(BoxTextProvider::new(provider)));
        self
    }

    /// Answers each user with the provider that `provider` gives, such as their tenant's own key. A
    /// callback whose users differ in the wire returns a [`BoxTextProvider`].
    ///
    /// ```ignore
    /// assistant.provider_with(async |_: &User| Ok(Anthropic::with_api_key(publication().await?.ai_key)))
    /// ```
    #[must_use]
    pub fn provider_with<F>(mut self, provider: F) -> Self
    where
        F: for<'a> ProviderWith<'a, U> + Send + Sync + 'static,
    {
        self.provider = Some(Source::PerUser(Arc::new(move |user| {
            let provider = provider(user);
            Box::pin(async move { Ok(BoxTextProvider::new(provider.await?)) })
        })));
        self
    }

    /// The provider that answers `user`: [`provider_with`](Self::provider_with)'s, the one that
    /// [`provider`](Self::provider) sets, or the environment's, which may be none.
    pub(crate) async fn provider_for(&self, user: &U) -> laravel::Result<Option<BoxTextProvider>> {
        match &self.provider {
            Some(Source::PerUser(provider)) => Ok(Some(provider(user).await?)),
            Some(Source::Fixed(provider)) => Ok(Some(provider.clone())),
            None => laravel::config()
                .section::<Settings>()
                .provider()
                .map_err(laravel::Error::msg),
        }
    }

    pub(crate) fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.suggestions.len() > MAX_SUGGESTIONS {
            problems.push(format!(
                "its assistant offers {} suggestions, and an empty conversation shows {MAX_SUGGESTIONS} at most: keep \
                 the questions that matter most",
                self.suggestions.len()
            ));
        }
        if !(1..=MOST_STEPS).contains(&self.max_steps) {
            problems.push(format!(
                "its assistant takes {} steps at most, and a run takes from 1 to {MOST_STEPS}",
                self.max_steps
            ));
        }
        if self.daily_token_budget == 0 {
            problems.push("its assistant's daily token budget is 0, which no message fits: raise it".to_owned());
        }
        problems
    }

    /// Whether `user` may open the assistant.
    pub(crate) async fn is_visible_to(&self, user: &U) -> laravel::Result<bool> {
        match &self.visible_for {
            Some(ability) => Ok(ability.check(user).await?.allowed()),
            None => Ok(true),
        }
    }

    /// Whether the panel can answer: a provider set in code, or one that the environment names.
    pub(crate) fn has_provider(&self) -> bool {
        self.provider_problem().is_none()
    }

    /// Why the assistant has no provider, which `halogen:doctor` reports.
    pub(crate) fn provider_problem(&self) -> Option<String> {
        if self.provider.is_some() {
            return None;
        }
        match laravel::config().section::<Settings>().provider() {
            Ok(Some(_)) => None,
            Ok(None) => Some(
                "AI_PROVIDER is unset, so the assistant is off: name a provider in .env, such as                  `AI_PROVIDER=anthropic` with `ANTHROPIC_API_KEY`"
                    .to_owned(),
            ),
            Err(problem) => Some(problem),
        }
    }

    // What the pages tell a user who may open the assistant, whose conversations answer under `path`, the panel's or its
    // tenant's.
    pub(crate) async fn prop(
        &self,
        user: &U,
        path: &str,
        has_screens: bool,
    ) -> laravel::Result<Option<AssistantPanel>> {
        if !self.has_provider() || !self.is_visible_to(user).await? {
            return Ok(None);
        }
        Ok(Some(AssistantPanel {
            conversations_url: format!("{path}/assistant/conversations"),
            screens_url: has_screens.then(|| format!("{path}/screens")),
            description: self.description.as_ref().map(Label::text),
            suggestions: self.suggestions.iter().map(Label::text).collect(),
            key_bindings: self.key_bindings.clone(),
            ..AssistantPanel::default()
        }))
    }
}

impl<U: Send + Sync + 'static> Default for Assistant<U> {
    fn default() -> Self {
        Self::new()
    }
}

impl<U> Clone for Assistant<U> {
    fn clone(&self) -> Self {
        Self {
            visible_for: self.visible_for.clone(),
            description: self.description.clone(),
            suggestions: self.suggestions.clone(),
            key_bindings: self.key_bindings.clone(),
            provider: self.provider.clone(),
            instructions: self.instructions.clone(),
            actions: self.actions.clone(),
            rate_limit: self.rate_limit,
            daily_token_budget: self.daily_token_budget,
            retention: self.retention,
            max_steps: self.max_steps,
        }
    }
}

impl<U> fmt::Debug for Assistant<U> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Assistant")
            .field("is_visible_to_all", &self.visible_for.is_none())
            .field("description", &self.description)
            .field("suggestions", &self.suggestions)
            .field("key_bindings", &self.key_bindings)
            .field("has_provider", &self.provider.is_some())
            .field("actions", &self.actions)
            .field("daily_token_budget", &self.daily_token_budget)
            .field("max_steps", &self.max_steps)
            .finish_non_exhaustive()
    }
}
