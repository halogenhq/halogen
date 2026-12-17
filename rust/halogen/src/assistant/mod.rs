//! The panel's assistant (P56): an AI that acts as the signed-in user, through the panel's own reads,
//! writes and actions, and asks before each write. [`Panel::assistant`](crate::Panel::assistant)
//! turns it on, and [`Panel::conversations`](crate::Panel::conversations) keeps what each user asked.

mod provider;
mod providers;
mod settings;
mod store;

use std::fmt;
use std::future::Future;
use std::sync::Arc;

use laravel::auth::Ability;

pub use self::provider::{
    BoxTextProvider, ContentPart, FinishReason, Message, ReplayBlock, Role, StepEvent, StepRequest, StepResponse,
    StepStream, TextProvider, ToolCall, ToolDefinition, ToolResult, Usage,
};
pub use self::providers::{Anthropic, OpenAi, OpenAiCompatible};
pub use self::settings::Settings;
pub use self::store::ConversationStore;
pub(crate) use self::store::{Conversations, of};
use crate::PanelUser;
use crate::i18n::Label;
use crate::resource::{BoxAbility, BoxFuture};
use crate::schema::{AssistantPanel, Key, KeyBinding};
use crate::widgets::{LoneWidget, Widget, lone};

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
    share_screens_for: Option<BoxAbility<U>>,
    widgets: Vec<Arc<dyn LoneWidget<U>>>,
    description: Option<Label>,
    suggestions: Vec<Label>,
    key_bindings: Vec<KeyBinding>,
    provider: Option<Source<U>>,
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

impl<U: Send + Sync + 'static> Assistant<U> {
    /// An assistant that every user whom the panel admits may open, with `mod+j` as its shortcut.
    pub fn new() -> Self {
        Self {
            visible_for: None,
            share_screens_for: None,
            widgets: Vec::new(),
            description: None,
            suggestions: Vec::new(),
            key_bindings: vec![KeyBinding::primary(Key::J)],
            provider: None,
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

    /// Lets the users whom `ability`, a policy method without a record such as
    /// `AdminPolicy::share_screens`, allows share the screens they saved with those who may open the
    /// assistant. Nobody shares one unless set.
    #[must_use]
    pub fn share_screens_for<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        self.share_screens_for = Some(BoxAbility::new(ability));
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
    #[expect(dead_code, reason = "the run, T56.6's, calls it")]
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
        problems
    }

    // What the pages tell a user who may open the assistant, whose conversations answer under `path`, the panel's or its
    // tenant's.
    pub(crate) async fn prop(
        &self,
        user: &U,
        path: &str,
        has_screens: bool,
    ) -> laravel::Result<Option<AssistantPanel>> {
        if !self.admits(user).await? {
            return Ok(None);
        }
        Ok(Some(AssistantPanel {
            can_share_screens: has_screens && self.can_share_screens(user).await?,
            conversations_url: format!("{path}/assistant/conversations"),
            screens_url: has_screens.then(|| format!("{path}/screens")),
            description: self.description.as_ref().map(Label::text),
            suggestions: self.suggestions.iter().map(Label::text).collect(),
            key_bindings: self.key_bindings.clone(),
        }))
    }
}

impl<U: PanelUser> Assistant<U> {
    /// Offers the widget `W` to the screens that the assistant composes, by its name, with its typed
    /// filters. Its own visibility decides who sees it there, as on a dashboard.
    ///
    /// # Panics
    ///
    /// When the assistant offers another widget of `W`'s name, so that the panel fails to boot.
    #[must_use]
    pub fn widget<W: Widget<User = U>>(mut self) -> Self {
        let widget = lone::<W>();
        assert!(
            self.widgets.iter().all(|offered| offered.name() != widget.name()),
            "the assistant offers two widgets named `{}`: declare another name for one of them with \
             `#[widget(name = \"..\")]`",
            widget.name()
        );
        self.widgets.push(widget);
        self
    }

    // The widget that the assistant offers under `name`.
    pub(crate) fn offered_widget(&self, name: &str) -> Option<&dyn LoneWidget<U>> {
        self.widgets
            .iter()
            .find(|widget| widget.name() == name)
            .map(|widget| &**widget)
    }
}

impl<U: Send + Sync + 'static> Assistant<U> {
    // Whether the user may open the assistant, and the screens that it composed.
    pub(crate) async fn admits(&self, user: &U) -> laravel::Result<bool> {
        match &self.visible_for {
            Some(ability) => Ok(ability.check(user).await?.allowed()),
            None => Ok(true),
        }
    }

    pub(crate) async fn can_share_screens(&self, user: &U) -> laravel::Result<bool> {
        match &self.share_screens_for {
            Some(ability) => Ok(ability.check(user).await?.allowed()),
            None => Ok(false),
        }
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
            share_screens_for: self.share_screens_for.clone(),
            widgets: self.widgets.clone(),
            description: self.description.clone(),
            suggestions: self.suggestions.clone(),
            key_bindings: self.key_bindings.clone(),
            provider: self.provider.clone(),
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
            .finish()
    }
}
