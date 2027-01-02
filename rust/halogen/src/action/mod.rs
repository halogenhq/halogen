//! Actions: typed operations that a user runs on a record from the panel (D26).
//!
//! An action is a type that implements [`Action`] for a model and the panel's user, and derives its wire name:
//!
//! ```ignore
//! use halogen::{Action, ActionDefinition, ActionResult, Input};
//! use laravel::auth::Access;
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Action)]
//! pub struct Publish;
//!
//! #[derive(Input, Serialize, Deserialize)]
//! pub struct PublishInput {
//!     pub published_at: Option<Timestamp>,
//! }
//!
//! impl Action for Publish {
//!     type Model = Post;
//!     type User = User;
//!     type Input = PublishInput;
//!
//!     fn definition(definition: ActionDefinition<Post, PublishInput>) -> ActionDefinition<Post, PublishInput> {
//!         definition
//!             .label("Publish")
//!             .requires_confirmation()
//!             .schema([DateTimePicker::new(PublishInput::published_at)])
//!             .visible_with(|post| !post.published)
//!     }
//!
//!     async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
//!         Ok(PostPolicy::publish(user, post))
//!     }
//!
//!     async fn handle(post: &mut Post, _user: &User, input: PublishInput) -> laravel::Result<ActionResult> {
//!         post.update().published(true).published_at(input.published_at.unwrap_or_else(Timestamp::now)).await?;
//!         Ok(ActionResult::success("Published."))
//!     }
//! }
//! ```
//!
//! The resource lists its record actions in `fn record_actions(actions: Actions<Self>) -> Actions<Self>`,
//! which `#[halogen::resource]` calls: `actions.add::<Publish>()`. Any resource and relation manager of
//! posts can add it. They are declared on the resource rather than on its `Table<Post>`, because an
//! action is typed by the panel's user too, while the table only knows the model. [`ActionGroup`] shows several in one dropdown menu,
//! and [`UrlAction`] opens a page for the record instead of running on the server:
//!
//! ```ignore
//! actions.add::<Publish>().group(
//!     ActionGroup::new()
//!         .add::<ChangeAuthor>()
//!         .add_url(UrlAction::new("View on blog").url_with(|post: &Post| format!("/blog/{}", post.slug))),
//! )
//! ```
//!
//! An action that asks for confirmation or has fields opens a modal first, which its definition's
//! `modal_*` methods and [`slide_over`](ActionDefinition::slide_over) shape.
//!
//! The table's selected records run [`BulkAction`]s, which the resource lists in
//! `fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>`, and [`BulkActionGroup`]
//! shows several in one dropdown menu.
//!
//! A [`ResourceAction`] runs on no record, such as pulling a partner's feed into the posts. The
//! resource places it in the header of any of its pages, `index_header_actions`,
//! `create_header_actions`, `edit_header_actions` and `view_header_actions`, which take
//! `Actions<Self>` as the rows do, or in its table's toolbar beside the bulk actions, with
//! `add_resource_action`. The list's export and import are such actions too, which `add_export` and
//! `add_import` place, and so is a [`ResourceUrlAction`], which opens a page on no record and
//! `add_resource_url` places.
//!
//! Halogen's own actions are types too: [`EditAction`], [`ViewAction`] and [`DeleteAction`] on a
//! record, and [`DeleteBulkAction`] on the selected ones. A resource without `record_actions` shows
//! Edit and Delete in each row's menu, and one without `toolbar_actions` offers Delete on the
//! selected records. The edit page's header shows View and Delete, the View page's shows Edit, and
//! the list's shows the import and the export that the resource configures.
//!
//! Nothing that reaches the server is identified by a string in code: the endpoint finds the action
//! by the name its type derives, and a test calls it as `call_action::<PostResource, Publish>(..)`.
//! A URL action has no endpoint, so it needs no type.

pub(crate) mod actions;
mod badges;
mod builtin;
pub(crate) mod bulk;
pub(crate) mod changes;
mod definition;
pub(crate) mod files;
pub(crate) mod followed;
mod force_delete;
pub(crate) mod form_action;
mod group;
pub(crate) mod impersonate;
pub(crate) mod input;
pub(crate) mod key_binding;
mod modal;
mod page;
mod panel;
mod panel_wide;
pub(crate) mod queued;
mod record;
mod record_less;
mod restore;
mod result;
mod revealed;
pub(crate) mod run;
#[cfg(test)]
mod tests;
pub(crate) mod trigger;
pub(crate) mod undo;
pub(crate) mod uploads;
mod url;

use std::future::Future;

use laravel::auth::Access;
use serde_json::{Map, Value};

pub use self::actions::Actions;
pub(crate) use self::actions::ActionsSpec;
pub(crate) use self::actions::{assert_same_panel, overlaps, shows_in};
pub use self::badges::ActionBadges;
use self::builtin::assert_not_builtin;
pub use self::builtin::{
    Attribute, DeleteAction, DeleteBulkAction, EditAction, IntoAttribute, IntoAttributes, IntoRelations,
    ReplicateAction, SaveSectionAction, ViewAction,
};
pub(crate) use self::builtin::{Replica, builtin_label_key, own_ability};
pub(crate) use self::bulk::BulkActionsSpec;
pub use self::bulk::{
    BulkAction, BulkActionGroup, BulkActionOf, BulkActions, BulkCheck, BulkCollectionAction, BulkOutcome, BulkReason,
    BulkRecord, BulkRecordAction, Fail, RecordOutcome, Selection, Skip,
};
pub use self::changes::changed;
pub use self::definition::{ActionDefinition, RowPatch};
pub(crate) use self::definition::{RateLimit, in_words};
pub use self::force_delete::{ForceDeleteAction, ForceDeleteBulkAction};
pub use self::form_action::{ClientAction, FormAction};
pub use self::group::ActionGroup;
pub use self::impersonate::ImpersonateAction;
pub use self::input::{Input, InputField};
pub use self::page::{PageAction, PageActionGroup, PageActions};
pub(crate) use self::panel::AnyPanelAction;
pub use self::panel::PanelAction;
pub(crate) use self::panel_wide::{AddedAction, Placement, PreparedBulk};
pub use self::panel_wide::{PanelBulkAction, PanelRecordAction, PanelResourceAction};
pub use self::queued::{IN_REQUEST_BUDGET, MAX_QUEUED_RECORDS, QueuedActions, QueuedKind, QueuedRun};
pub use self::record::{ActionState, RecordAction};
pub use self::record_less::{RecordLessAction, ResourceAction};
pub use self::restore::{RestoreAction, RestoreBulkAction};
pub use self::result::{ActionResult, ActionStep};
pub(crate) use self::result::{PendingQueue, is_downloading, start_download};
pub use self::revealed::RevealedValues;
pub use self::run::{ActionsAccess, ModalAccess};
pub(crate) use self::url::UrlActionSpec;
pub use self::url::{PageUrlAction, ResourceUrlAction, UrlAction};
pub use crate::relation_manager::{
    AssociateAction, AttachAction, CreateAction, DetachAction, DetachBulkAction, DissociateAction, DissociateBulkAction,
};
use crate::resource::{ErasedRecord, ModelResource};
pub use crate::schema::Outcome;

/// The definition of the action `A` of the resource `R`.
pub type Definition<A, R> = ActionDefinition<<R as ModelResource>::Model, <A as ActionOf<R>>::Input>;

/// An action that another action's modal offers beside its submit button, through
/// [`extra_footer_action`](ActionDefinition::extra_footer_action), whose input `P` it starts from:
/// Publish's "Schedule instead" schedules the post for the time that Publish's modal holds.
///
/// ```ignore
/// impl FooterAction<PublishInput> for SchedulePost {
///     fn fill(_post: &Post, _user: &User, publish: PublishInput) -> SchedulePostInput {
///         SchedulePostInput { publish_at: publish.published_at }
///     }
/// }
/// ```
///
/// It is an [`Action`] of its parent's model and user, which runs under its own `authorize`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't open from the footer of a modal whose input is `{P}`",
    label = "no `impl halogen::action::FooterAction<{P}>` for this type",
    note = "implement `halogen::action::FooterAction<{P}>` for `{Self}`, which fills its modal from that input"
)]
pub trait FooterAction<P>: Action {
    /// The input that the action's modal opens with on `record`, read from the parent modal's
    /// validated input, `parent`.
    fn fill(record: &Self::Model, user: &Self::User, parent: P) -> Self::Input;
}

struct Footer<U> {
    action: RecordAction<U>,
    // Reads the parent modal's valid values.
    fill: fn(&ErasedRecord<'_>, &U, Map<String, Value>) -> laravel::Result<Value>,
}

impl<U: Send + Sync + 'static> Footer<U> {
    fn new<A, P>() -> Self
    where
        P: Input,
        A: FooterAction<P, User = U>,
    {
        let mut action = RecordAction::new::<A, ()>(|definition| definition);
        // The footer's modal opens on its parent's record, from which `fill` reads its input.
        action.schema.record_modal = true;
        Self {
            action,
            fill: |record, user, parent| {
                let input = A::fill(record.downcast_ref()?, user, P::decode(parent)?);
                Ok(serde_json::to_value(input)?)
            },
        }
    }
}

pub(crate) fn requires_version<R, A: ActionOf<R>>() -> bool {
    A::definition(ActionDefinition::new()).spec.requires_version
}

/// The name of an action on the wire: its type's name in kebab case, such as `publish-selected`
/// for `PublishSelected`. `#[derive(halogen::Action)]` implements it, so a renamed action shows in
/// the schema.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no action name",
    label = "derive the name of this action",
    note = "add `#[derive(halogen::Action)]` to `{Self}`"
)]
pub trait ActionName {
    /// The action's name, such as `publish-selected`.
    const NAME: &'static str;

    /// The type's name, such as `PublishSelected`, which names the action's own `authorize` for the
    /// panel's [`abilities`](crate::AnyPanel::abilities) and its
    /// [`authorize_with`](crate::Panel::authorize_with) hooks: `PublishSelected::authorize`. The
    /// derive writes it. Empty, by default, leaves the check unnamed, so that it runs as written.
    const OWNER: &'static str = "";
}

/// An action on the records of a model, such as publishing a post. Every resource and relation manager
/// of the model, in a panel of the same user, can add it.
///
/// `authorize` decides whether the user may run the action on a record, usually through a policy
/// method; a record it denies doesn't offer the action, and a request that runs it anyway gets a
/// `403` with the denial's message. `handle` runs the action: it writes the record through the
/// model, as `post.update().published(true).await`, so the model's hooks and events run.
///
/// The panel runs `handle` inside the resource's write transaction, when the panel has one, and
/// dispatches [`ActionRan`](crate::events::ActionRan) after it with the changes to the form's
/// columns, and what `handle` reported with [`changed`]. An error from `handle` rolls the write back; a client error such as
/// `laravel::abort_with(409, "..")` shows its message as a danger toast.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action",
    label = "no `impl halogen::Action` for this type",
    note = "implement `halogen::Action` for `{Self}`, and add it to a resource's `record_actions`"
)]
pub trait Action: ActionName + Send + Sync + 'static {
    /// The model whose records the action runs on.
    type Model: Send + Sync + 'static;

    /// The panel's user, who runs the action.
    type User: Send + Sync + 'static;

    /// What the action's modal collects, which `handle` receives: `()` for no modal, or a struct
    /// that derives `halogen::Input`.
    type Input: Input;

    /// How the action shows, and on which records, built on `definition`, as a resource's `form`
    /// builds on the form it is given, so that the closures' records are typed. By default, a button
    /// with the type's name.
    fn definition(
        definition: ActionDefinition<Self::Model, Self::Input>,
    ) -> ActionDefinition<Self::Model, Self::Input> {
        definition
    }

    /// Whether `user` may run the action on `record`. `Access::deny`'s message is the error of a
    /// request that runs it anyway, and the tooltip of an action marked `authorization_tooltip()`.
    fn authorize(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action on `record`, with the modal's validated `input`.
    fn handle(
        record: &mut Self::Model,
        user: &Self::User,
        input: Self::Input,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// What the resource `R` can run on one of its records: each [`Action`], and Halogen's own, such as
/// [`EditAction`], which check and write through `R`. Implement [`Action`] for an action of your own.
pub trait ActionOf<R>: ActionName + Send + Sync + 'static {
    /// The model whose records the action runs on.
    type Model: Send + Sync + 'static;

    /// The panel's user, who runs the action.
    type User: Send + Sync + 'static;

    /// What the action's modal collects.
    type Input: Input;

    /// How the action shows, as [`Action::definition`] does.
    fn definition(definition: ActionDefinition<Self::Model, Self::Input>)
    -> ActionDefinition<Self::Model, Self::Input>;

    /// Whether `user` may run the action on `record`.
    fn authorize(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action on `record`, with the modal's validated `input`.
    fn handle(
        record: &mut Self::Model,
        user: &Self::User,
        input: Self::Input,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

impl<A: Action, R> ActionOf<R> for A {
    type Model = A::Model;
    type User = A::User;
    type Input = A::Input;

    fn definition(definition: ActionDefinition<A::Model, A::Input>) -> ActionDefinition<A::Model, A::Input> {
        <A as Action>::definition(definition)
    }

    fn authorize(user: &A::User, record: &A::Model) -> impl Future<Output = laravel::Result<Access>> + Send {
        <A as Action>::authorize(user, record)
    }

    fn handle(
        record: &mut A::Model,
        user: &A::User,
        input: A::Input,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send {
        <A as Action>::handle(record, user, input)
    }
}
