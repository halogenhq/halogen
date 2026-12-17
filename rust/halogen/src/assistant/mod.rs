//! The panel's assistant (P56): an AI that acts as the signed-in user, through the panel's own reads,
//! writes and actions, and asks before each write. [`Panel::assistant`](crate::Panel::assistant)
//! turns it on, and [`Panel::conversations`](crate::Panel::conversations) keeps what each user asked.

mod store;

use std::fmt;

use laravel::auth::Ability;

pub use self::store::ConversationStore;
pub(crate) use self::store::{Conversations, of};
use crate::i18n::Label;
use crate::resource::BoxAbility;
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
}

/// The most suggestions that an empty conversation shows.
const MAX_SUGGESTIONS: usize = 6;

impl<U: Send + Sync + 'static> Assistant<U> {
    /// An assistant that every user whom the panel admits may open, with `mod+j` as its shortcut.
    pub fn new() -> Self {
        Self {
            visible_for: None,
            description: None,
            suggestions: Vec::new(),
            key_bindings: vec![KeyBinding::primary(Key::J)],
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
        if let Some(ability) = &self.visible_for
            && !ability.check(user).await?.allowed()
        {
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
            .finish()
    }
}
