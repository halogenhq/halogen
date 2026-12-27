use std::fmt;
use std::marker::PhantomData;

use crate::Input;
use crate::action::{ActionName, ActionOf};
use crate::model_column::IntoModelColumns;
use crate::relation_manager::OwnedBy;
use crate::resource::engine::managers::ManagesRelation;
use crate::resource::{ActionInput, ActionToolSpec, Exposure, ModelResource};

/// What a resource opens to AI, such as the clients of the panel's MCP server, which its `fn ai`
/// returns: nothing by default (D49), its reads, each write and action as it opens them, and never the
/// fields it keeps out. A resource that declares none opens its reads when the panel opens it with
/// [`ResourceAdditions::open_to_ai`](crate::ResourceAdditions::open_to_ai).
///
/// ```ignore
/// fn ai() -> AiAccess<Self> {
///     AiAccess::read()
///         .description("The magazine's posts, from pitch to publication.")
///         .update()
///         .action::<Publish>()
///         .without_fields([Post::fee])
/// }
/// ```
///
/// The credential's scopes and the user's policies narrow what it opens, and never the other way
/// round. An action or a bulk action that the resource doesn't run fails the panel's boot, naming
/// both.
pub struct AiAccess<R> {
    exposure: Exposure,
    resource: PhantomData<fn() -> R>,
}

impl<R: ModelResource> AiAccess<R> {
    fn of(exposure: Exposure) -> Self {
        Self {
            exposure,
            resource: PhantomData,
        }
    }

    pub(crate) fn undeclared() -> Self {
        Self::of(Exposure::undeclared())
    }

    /// The records' reads: listing, reading and searching them.
    pub fn read() -> Self {
        Self::of(Exposure::read())
    }

    /// Nothing at all: the resource stays out of what the tools describe, and its records out of every
    /// answer, whatever the panel opens.
    pub fn none() -> Self {
        Self::of(Exposure::none())
    }

    /// Opens creating a record.
    #[must_use]
    pub fn create(mut self) -> Self {
        self.exposure.creates = true;
        self
    }

    /// Opens updating a record.
    #[must_use]
    pub fn update(mut self) -> Self {
        self.exposure.updates = true;
        self
    }

    /// Opens deleting a record.
    #[must_use]
    pub fn delete(mut self) -> Self {
        self.exposure.deletes = true;
        self
    }

    /// Opens the action `A`, which the resource runs on a record or on none.
    #[must_use]
    pub fn action<A: ActionName>(mut self) -> Self {
        self.exposure.push_action(A::NAME);
        self
    }

    /// Opens the action `A` with a tool of its own, which `tool` describes: words that tell the model
    /// when to run it, and an input that the model fills in place of the action's modal, which turns
    /// into the modal's input and passes the modal's rules too. The action's `authorize` and `handle`
    /// stay its own.
    ///
    /// ```ignore
    /// .action_with::<Publish>(|tool| tool.description("Publish the post now.").input::<PublishNow>())
    /// ```
    #[must_use]
    pub fn action_with<A>(mut self, tool: impl FnOnce(ActionTool<A::Input>) -> ActionTool<A::Input>) -> Self
    where
        A: ActionOf<R, Model = R::Model, User = R::User>,
    {
        let tool = tool(ActionTool {
            description: None,
            input: None,
            modal: PhantomData,
        });
        self.exposure.push_action_tool(ActionToolSpec {
            action: A::NAME,
            description: tool.description,
            input: tool.input,
        });
        self
    }

    /// Opens the bulk action `A`, which the resource's toolbar runs on selected records.
    #[must_use]
    pub fn bulk_action<A: ActionName>(mut self) -> Self {
        self.exposure.push_bulk_action(A::NAME);
        self
    }

    /// Opens the relation manager `M`'s attach, detach, associate and dissociate, as the resource
    /// lists it among its `relation_managers`: `relation_manager::<TagsRelationManager>()`.
    #[must_use]
    pub fn relation_manager<M>(mut self) -> Self
    where
        M: ManagesRelation<R::User> + OwnedBy<R::Model> + Default,
    {
        self.exposure.push_relation_manager(M::default().relationship());
        self
    }

    /// Keeps `columns` out of every answer, whoever asks, and so out of every search, filter, sort
    /// and aggregate too: `without_fields([Post::fee])`.
    #[must_use]
    pub fn without_fields(mut self, columns: impl IntoModelColumns<R::Model>) -> Self {
        self.exposure.exclude_fields(columns.into_names());
        self
    }

    /// Lets everyone who may post in a record's discussion ask the assistant there, which reads the
    /// discussion's messages and `columns` of the record, and nothing else:
    /// `discussion_fields((Post::title, Post::excerpt))`, or `discussion_fields(())` for the messages
    /// alone.
    ///
    /// Every reader of the discussion reads the answer, so each page with the discussion shows them the
    /// columns: one that a page leaves out, or that a rule hides from some readers, fails the panel's boot.
    #[must_use]
    pub fn discussion_fields(mut self, columns: impl IntoModelColumns<R::Model>) -> Self {
        self.exposure.discussion_fields = Some(columns.into_names());
        self
    }

    /// What the resource is for, which tells the model when to reach for it.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.exposure.description = Some(description.into());
        self
    }
}

/// The tool that an action runs with for AI, which [`AiAccess::action_with`] builds on the action's
/// modal input `I`.
pub struct ActionTool<I> {
    description: Option<String>,
    input: Option<ActionInput>,
    modal: PhantomData<fn() -> I>,
}

impl<I: Input> ActionTool<I> {
    /// What the action does and when the model runs it, in place of its label alone.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Takes `T` from the model in place of the modal's input, a simpler or stabler shape, which turns
    /// into the modal's input that the action's rules then check.
    #[must_use]
    pub fn input<T>(mut self) -> Self
    where
        T: Input + Into<I>,
    {
        self.input = Some(ActionInput::of::<I, T>());
        self
    }
}

impl<I> fmt::Debug for ActionTool<I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActionTool")
            .field("description", &self.description)
            .field("has_input", &self.input.is_some())
            .finish()
    }
}

impl<R> From<AiAccess<R>> for Exposure {
    fn from(access: AiAccess<R>) -> Self {
        access.exposure
    }
}

impl<R> fmt::Debug for AiAccess<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("AiAccess").field(&self.exposure).finish()
    }
}
