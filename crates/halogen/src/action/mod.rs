//! Actions: typed operations that a user runs on a record from the panel (D26).
//!
//! An action is a type that implements [`Action`] for a resource, and derives its wire name:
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
//! impl Action<PostResource> for Publish {
//!     type Input = PublishInput;
//!
//!     fn definition(definition: ActionDefinition<Post, PublishInput>) -> ActionDefinition<Post, PublishInput> {
//!         definition
//!             .label("Publish")
//!             .requires_confirmation()
//!             .schema((DateTimePicker::new(PublishInput::published_at),))
//!             .visible(|post| !post.published)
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
//! which `#[halogen::resource]` calls: `actions.add::<Publish>()`. They are declared on the resource
//! rather than on its `Table<Post>`, because an action is typed by the resource, which knows the
//! user, while the table only knows the model. [`ActionGroup`] shows several in one dropdown menu,
//! and [`UrlAction`] opens a page for the record instead of running on the server:
//!
//! ```ignore
//! actions.add::<Publish>().group(
//!     ActionGroup::new()
//!         .add::<ChangeAuthor>()
//!         .add_url(UrlAction::new("View on blog").url(|post: &Post| format!("/blog/{}", post.slug))),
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
//! `add_import` place.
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

mod builtin;
pub(crate) mod bulk;
mod definition;
mod force_delete;
pub(crate) mod form_action;
mod group;
pub(crate) mod impersonate;
pub(crate) mod input;
pub(crate) mod key_binding;
mod modal;
mod page;
pub(crate) mod queued;
mod record_less;
mod relationships;
mod restore;
pub(crate) mod trigger;
pub(crate) mod undo;
mod url;
mod user_menu;

use std::any::TypeId;
use std::collections::BTreeMap;
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use laravel::http::Download;
use laravel::rate_limit;
use serde_json::{Map, Value};

use self::builtin::assert_not_builtin;
pub use self::builtin::{
    DeleteAction, DeleteBulkAction, EditAction, Replica, ReplicateAction, SaveSectionAction, ViewAction,
};
pub use self::bulk::{
    BulkAction, BulkActionGroup, BulkActions, BulkCollectionAction, BulkOutcome, BulkReason, BulkRecord,
    BulkRecordAction, Fail, RecordOutcome, Selection, Skip,
};
pub(crate) use self::definition::RateLimit;
pub use self::definition::{ActionDefinition, RowPatch};
use self::definition::{Authorization, Denied, Fill, PerRecord, RecordFn};
pub use self::force_delete::{ForceDeleteAction, ForceDeleteBulkAction};
pub use self::form_action::{ClientAction, FormAction};
pub use self::group::ActionGroup;
pub use self::impersonate::ImpersonateAction;
pub use self::input::{Input, InputField};
use self::modal::RecordModal;
pub use self::page::{PageAction, PageActionGroup, PageActions};
use self::queued::assert_queueable;
pub use self::queued::{IN_REQUEST_BUDGET, MAX_QUEUED_RECORDS, QueuedActions, QueuedKind, QueuedRun};
pub use self::record_less::{RecordLessAction, ResourceAction};
pub use self::relationships::Relationships;
pub(crate) use self::relationships::unrelated_selects;
pub use self::restore::{RestoreAction, RestoreBulkAction};
pub use self::url::UrlAction;
pub(crate) use self::url::kebab_case;
use self::url::{UrlFn, safe_url};
pub(crate) use self::user_menu::MenuAction;
pub use self::user_menu::UserMenuAction;
use crate::PanelId;
use crate::auth::confirmation;
use crate::form::state::live_fields_problem;
use crate::form::{FileRules, Form, Operation, StoredFiles, has_uploads, store_files, upload_rules};
use crate::http::PanelUser;
use crate::http::precognition::Precognition;
use crate::i18n::Label;
use crate::panel::AnyPanel;
use crate::panel_id::PanelKey;
pub use crate::relation_manager::{
    AssociateAction, AttachAction, CreateAction, DetachAction, DetachBulkAction, DissociateAction, DissociateBulkAction,
};
use crate::resource::{BoxFuture, DeleteUsing, ModelResource, SaveUsing};
use crate::schema::BuiltinActionName;
pub use crate::schema::Outcome;
use crate::{Notification, NotificationAction, Panel, schema};

/// The definition of the action `A` of the resource `R`.
pub type Definition<A, R> = ActionDefinition<<R as ModelResource>::Model, <A as Action<R>>::Input>;

/// The model of the resource `R`.
type Model<R> = <R as ModelResource>::Model;

/// The user of the resource `R`.
type User<R> = <R as ModelResource>::User;

/// An action that another action's modal offers beside its submit button, through
/// [`extra_footer_action`](ActionDefinition::extra_footer_action), whose input `P` it starts from:
/// Publish's "Schedule instead" schedules the post for the time that Publish's modal holds.
///
/// ```ignore
/// impl FooterAction<PublishInput> for SchedulePost {
///     type Resource = PostResource;
///
///     fn fill(_post: &Post, _user: &User, publish: PublishInput) -> SchedulePostInput {
///         SchedulePostInput { publish_at: publish.published_at }
///     }
/// }
/// ```
///
/// It is also an [`Action`] of its resource, which runs it under its own `authorize`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't open from the footer of a modal whose input is `{P}`",
    label = "no `impl halogen::action::FooterAction<{P}>` for this type",
    note = "implement `halogen::action::FooterAction<{P}>` for `{Self}`, which fills its modal from that input"
)]
pub trait FooterAction<P>: ActionName + Send + Sync + 'static {
    /// The resource whose records the action runs on: its parent's.
    type Resource: ModelResource;

    /// The input that the action's modal opens with on `record`, read from the parent modal's
    /// validated input, `parent`.
    fn fill(
        record: &Model<Self::Resource>,
        user: &User<Self::Resource>,
        parent: P,
    ) -> <Self as Action<Self::Resource>>::Input
    where
        Self: Action<Self::Resource>;
}

/// An action in another's modal footer, of the resource `R`, whose parent's input is `I`.
struct Footer<R: ModelResource, I> {
    action: RecordAction<R>,
    /// The action's input, as JSON, from the record, the user and the parent's validated input.
    fill: fn(&R::Model, &R::User, I) -> laravel::Result<Value>,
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
}

/// An action on the records of the resource `R`, such as publishing a post.
///
/// `authorize` decides whether the user may run the action on a record, usually through a policy
/// method; a record it denies doesn't offer the action, and a request that runs it anyway gets a
/// `403` with the denial's message. `handle` runs the action: it writes the record through the
/// model, as `post.update().published(true).await`, so the model's hooks and events run.
///
/// The panel runs `handle` inside the resource's write transaction, when the panel has one, and
/// dispatches [`ActionRan`](crate::events::ActionRan) after it with the changes to the form's
/// columns. An error from `handle` rolls the write back; a client error such as
/// `laravel::abort_with(409, "..")` shows its message as a danger toast.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action of `{R}`",
    label = "no `impl halogen::Action<{R}>` for this type",
    note = "implement `halogen::Action<{R}>` for `{Self}`, and add it to the resource's `record_actions`"
)]
pub trait Action<R: ModelResource>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives: `()` for no modal, or a struct
    /// that derives `halogen::Input`.
    type Input: Input;

    /// How the action shows, and on which records, built on `definition`, as a resource's `form`
    /// builds on the form it is given, so that the closures' records are typed.
    fn definition(definition: ActionDefinition<R::Model, Self::Input>) -> ActionDefinition<R::Model, Self::Input>;

    /// Whether `user` may run the action on `record`. `Access::deny`'s message is the error of a
    /// request that runs it anyway, and the tooltip of an action marked `authorization_tooltip()`.
    fn authorize(user: &R::User, record: &R::Model) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action on `record`, with the modal's validated `input`.
    fn handle(
        record: &mut R::Model,
        user: &R::User,
        input: Self::Input,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// What a run of an action leads to: the toast it shows, and the page it goes to, or the file it
/// downloads. Without a [`redirect`](Self::redirect), the user stays on the page the action ran from.
///
/// ```ignore
/// Ok(ActionResult::success("Comment approved."))
/// Ok(ActionResult::success(Notification::new("Published.").body(post.title.clone()).persistent())
///     .redirect(PostResource::url(ResourcePage::View(&post.id))?))
/// Ok(ActionResult::danger("The newsletter service refused the issue."))
/// Ok(ActionResult::none().redirect_external(format!("https://pay.example.com/invoices/{}", invoice.id)).open_in_new_tab())
/// Ok(ActionResult::download(Download::stream("statement.csv", rows)))
/// Ok(ActionResult::partial(["Emailed the readers"], [ActionStep::new("Posted to the partner feed").reason("The feed is down")]))
/// Ok(ActionResult::success("Published.").data(Published { at: post.published_at }))
/// ```
///
/// The toast, the redirect and the download are the run's presentation, which the panel shows.
/// [`data`](Self::data) carries the action's application data beside them, for the interfaces
/// that read a run's outcome rather than its words.
///
/// A redirect elsewhere than a visit goes only to a URL that is relative, or whose scheme is `http`,
/// `https`, `mailto` or `tel`: any other, such as `javascript:`, fails the run with a `500`, and the
/// page stays.
#[derive(Debug)]
pub struct ActionResult {
    pub(crate) notification: Option<Notification>,
    redirect: Option<Redirect>,
    download: Option<Download>,
    /// The input of a download action's run, once it is valid, which the download's link runs with.
    pending_download: Option<Map<String, Value>>,
    /// The input of a queued action's run, once it is valid, which its job runs with, and the
    /// action's label.
    pending_queue: Option<(Map<String, Value>, String)>,
    /// The steps that a run finished and those it didn't, for a run that did part of its work.
    partial: Option<Partial>,
    /// The action's application data, as JSON, or the error that serializing it gave.
    data: Option<Result<Value, String>>,
    /// The name of the record action that undoes the run, which its toast offers.
    undo: Option<&'static str>,
}

/// The steps of a run that did part of its work (see [`ActionResult::partial`]).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Partial {
    completed: Vec<ActionStep>,
    incomplete: Vec<ActionStep>,
}

/// A step of an action's run, which [`ActionResult::partial`] reports as finished or not: a label,
/// and why it didn't finish, when it says.
///
/// ```ignore
/// ActionStep::new("Posted to the partner feed").reason("The feed is down")
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionStep {
    label: String,
    reason: Option<String>,
}

impl ActionStep {
    /// The step labelled `label`, such as "Emailed the readers".
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            reason: None,
        }
    }

    /// Why the step didn't finish, which the toast shows beside its label.
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// The step as the toast lists it: its label, with its reason after it.
    fn text(&self, panel: &dyn Translate) -> String {
        match &self.reason {
            Some(reason) => panel.trans(
                "actions.partial.step_because",
                &[("label", &self.label), ("reason", reason)],
            ),
            None => self.label.clone(),
        }
    }
}

impl From<&str> for ActionStep {
    fn from(label: &str) -> Self {
        Self::new(label)
    }
}

impl From<String> for ActionStep {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

/// Where a run of an action goes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Redirect {
    /// A visit to a page, such as one of the panel's.
    Visit(String),
    /// A full page load of a URL, such as another site's, through `inertia::location`.
    External(String),
    /// A URL that opens in a new tab, while the page stays.
    NewTab(String),
}

impl ActionResult {
    /// Shows `notification` as a success toast: a title, as in `success("Published.")`, or a
    /// [`Notification`] with a body, actions or a duration, whose status this sets.
    pub fn success(notification: impl Into<Notification>) -> Self {
        Self::notify(notification.into().status(schema::Status::Success))
    }

    /// Shows `notification` as a danger toast, as [`success`](Self::success) shows a success one,
    /// for a run that did nothing the user asked for, such as a refused delivery.
    pub fn danger(notification: impl Into<Notification>) -> Self {
        Self::notify(notification.into().status(schema::Status::Danger))
    }

    /// Shows no toast of its own. A page's `submit` then shows the panel's "Saved.".
    pub fn none() -> Self {
        Self {
            notification: None,
            redirect: None,
            download: None,
            pending_download: None,
            pending_queue: None,
            partial: None,
            data: None,
            undo: None,
        }
    }

    /// Reports a run that did part of its work: the steps in `completed` finished and those in
    /// `incomplete` didn't, for an action that does useful work before a later step fails, such as an
    /// issue emailed to its readers whose post to a partner's feed failed. The panel shows it as a
    /// warning toast titled "Done in part" that lists both, never as a success.
    pub fn partial(
        completed: impl IntoIterator<Item = impl Into<ActionStep>>,
        incomplete: impl IntoIterator<Item = impl Into<ActionStep>>,
    ) -> Self {
        Self {
            partial: Some(Partial {
                completed: completed.into_iter().map(Into::into).collect(),
                incomplete: incomplete.into_iter().map(Into::into).collect(),
            }),
            ..Self::none()
        }
    }

    /// Whether the run did part of its work (see [`partial`](Self::partial)).
    pub fn is_partial(&self) -> bool {
        self.partial.is_some()
    }

    /// Carries `value`, the action's application data, such as the time a post was published, beside
    /// the run's presentation. The panel's toast, redirect and download don't show it; the
    /// interfaces that read a run's outcome rather than its words return it. A value that doesn't
    /// serialize fails the run with a `500`.
    pub fn data(mut self, value: impl serde::Serialize) -> Self {
        self.data = Some(serde_json::to_value(value).map_err(|error| error.to_string()));
        self
    }

    /// The action's application data, as JSON, which [`data`](Self::data) carries.
    ///
    /// # Errors
    ///
    /// When the value didn't serialize.
    pub fn data_value(&self) -> laravel::Result<Option<&Value>> {
        match &self.data {
            None => Ok(None),
            Some(Ok(value)) => Ok(Some(value)),
            Some(Err(error)) => Err(laravel::Error::msg(format!(
                "the action's data doesn't serialize: {error}"
            ))),
        }
    }

    /// Shows `notification` with the status it has, such as an `Info` toast that tells what the run
    /// found.
    pub fn notify(notification: Notification) -> Self {
        Self {
            notification: Some(notification),
            ..Self::none()
        }
    }

    /// Answers with `download`, a file that the browser saves while the page stays, such as a
    /// statement that `laravel::http::Download::stream` writes as it sends it. Only a record action
    /// whose definition [`downloads`](ActionDefinition::downloads) may answer with one: the panel
    /// fails the run of any other with a `500`. A download shows no toast.
    pub fn download(download: Download) -> Self {
        Self {
            download: Some(download),
            ..Self::none()
        }
    }

    /// The result with `notification`'s toast when it shows none of its own.
    pub(crate) fn or_notify(mut self, notification: impl FnOnce() -> Notification) -> Self {
        self.notification.get_or_insert_with(notification);
        self
    }

    /// The result with `action` under its toast, which the panel's "Done." titles when the run
    /// shows none of its own.
    pub(crate) fn with_toast_action(mut self, action: NotificationAction, panel: &dyn Translate) -> Self {
        let toast = self
            .notification
            .take()
            .unwrap_or_else(|| Notification::new(panel.trans("actions.done", &[])).status(schema::Status::Success));
        self.notification = Some(toast.action(action));
        self
    }

    /// The result with `action` under its toast, as [`with_toast_action`](Self::with_toast_action)
    /// puts it, and the toast staying until the user closes it, so that the user has the time to undo
    /// the run.
    pub(crate) fn with_undo_action(self, action: NotificationAction, panel: &dyn Translate) -> Self {
        let mut result = self.with_toast_action(action, panel);
        result.notification = result.notification.map(Notification::persistent);
        result
    }

    /// Offers to undo the run with the record action `A` of the same resource, on the record that the
    /// run ran on: the run's toast stays until the user closes it, with `A` under it, for a user whom
    /// `A` lets run on the record as the run left it. `A` collects no input, and is one of the
    /// resource's record actions, or of its edit and View pages' headers; the panel fails the run
    /// with a `500` otherwise. The built-in [`DeleteAction`] offers [`RestoreAction`] so on a resource
    /// that soft-deletes its records.
    ///
    /// ```ignore
    /// async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
    ///     post.update().archived_at(laravel::now()).await?;
    ///     Ok(ActionResult::success("Archived.").undo::<Unarchive>())
    /// }
    /// ```
    ///
    /// The toast offers `A` like any other record action, so `A` authorizes and runs on its own. To
    /// put back what a run changed on several records, declare the action
    /// [`undoable`](ActionDefinition::undoable) instead.
    pub fn undo<A: ActionName>(mut self) -> Self {
        self.undo = Some(A::NAME);
        self
    }

    /// Takes the name of the record action that undoes the run (see [`undo`](Self::undo)).
    pub(crate) fn take_undo(&mut self) -> Option<&'static str> {
        self.undo.take()
    }

    /// Goes to `url` after the run, with an Inertia visit, such as
    /// `PostResource::url(ResourcePage::Edit(&post.id))?`.
    pub fn redirect(mut self, url: impl Into<String>) -> Self {
        self.redirect = Some(Redirect::Visit(url.into()));
        self
    }

    /// Goes to `url` after the run with a full page load, through `inertia::location`, as another
    /// site's page needs, such as a payment provider's.
    pub fn redirect_external(mut self, url: impl Into<String>) -> Self {
        self.redirect = Some(Redirect::External(url.into()));
        self
    }

    /// Opens the redirect's URL in a new tab instead, while the page the action ran from stays and
    /// shows the run's toast.
    pub fn open_in_new_tab(mut self) -> Self {
        if let Some(Redirect::Visit(url) | Redirect::External(url)) = self.redirect.take() {
            self.redirect = Some(Redirect::NewTab(url));
        }
        self
    }

    /// The result of a download action's first request, which checked the run with `input`: the
    /// page then downloads its file from a one-time link, where the action runs.
    fn pending_download(input: Map<String, Value>) -> Self {
        Self {
            pending_download: Some(input),
            ..Self::none()
        }
    }

    /// Whether the run is a download action's first request, which checked it and leaves the action
    /// to the download's link.
    pub fn is_pending_download(&self) -> bool {
        self.pending_download.is_some()
    }

    /// Takes the input of a download action's checked run, which waits for its download's link.
    pub(crate) fn take_pending_download(&mut self) -> Option<Map<String, Value>> {
        self.pending_download.take()
    }

    /// The result of a queued action's request, which checked the run with `input`: its job runs
    /// the action labelled `label`.
    fn pending_queue(input: Map<String, Value>, label: String) -> Self {
        Self {
            pending_queue: Some((input, label)),
            ..Self::none()
        }
    }

    /// Whether the run is a queued action's request, which checked it and leaves the action to its
    /// job.
    pub fn is_pending_queue(&self) -> bool {
        self.pending_queue.is_some()
    }

    /// Takes the input of a queued action's checked run, which its job runs with, and the action's
    /// label.
    pub(crate) fn take_pending_queue(&mut self) -> Option<(Map<String, Value>, String)> {
        self.pending_queue.take()
    }

    /// Takes the file that the action answered with.
    pub(crate) fn take_download(&mut self) -> Option<Download> {
        self.download.take()
    }

    /// The run's toast and the page it visits, for a run that the browser answers itself, such as a
    /// form action's. A full page load, a new tab and a file aren't one, which fails the run with a
    /// `500`.
    pub(crate) fn into_visit(self, panel: &dyn Translate) -> laravel::Result<(Option<Notification>, Option<String>)> {
        self.data_value()?;
        let notification = self.toast(panel);
        match (self.redirect, self.download.is_some()) {
            (None, false) => Ok((notification, None)),
            (Some(Redirect::Visit(url)), false) => Ok((notification, Some(url))),
            _ => Err(laravel::Error::msg(
                "this action can only visit a page: a full page load, a new tab or a download needs a page's action",
            )),
        }
    }

    /// The answer to the run: its toast, then the page it goes to, which keeps `referer`'s query
    /// string when it is that page (see [`keep_list_query`]), or back. A URL whose scheme the panel
    /// refuses, and a file, which only a download action's link answers with, fail the run with a
    /// `500`.
    pub(crate) fn respond(
        self,
        panel: &dyn Translate,
        referer: Option<&str>,
    ) -> laravel::Result<laravel::http::Response> {
        use laravel::http::{IntoResponse, Redirect as To};

        if self.download.is_some() {
            return Err(laravel::Error::msg(
                "the action answered with a download: declare `downloads()` in its definition",
            ));
        }
        self.data_value()?;
        let notification = self.toast(panel);
        let redirect = match self.redirect {
            Some(Redirect::External(url)) => Some(Redirect::External(allowed_url(url)?)),
            Some(Redirect::NewTab(url)) => Some(Redirect::NewTab(allowed_url(url)?)),
            redirect => redirect,
        };
        if let Some(notification) = notification {
            notification.send()?;
        }
        Ok(match redirect {
            None => To::back().into_response(),
            Some(Redirect::Visit(to)) => To::to(keep_list_query(to, referer)).into_response(),
            Some(Redirect::External(url)) => laravel::inertia::location(url)?.into_response(),
            Some(Redirect::NewTab(url)) => {
                laravel::inertia::flash("openUrl", url)?;
                To::back().into_response()
            }
        })
    }
}

impl ActionResult {
    /// The run's toast: its own, or for a run that did part of its work, a warning whose body lists the
    /// steps that finished and those that didn't, titled by the panel or by a bulk run's summary.
    fn toast(&self, panel: &dyn Translate) -> Option<Notification> {
        let Some(partial) = &self.partial else {
            return self.notification.clone();
        };
        let list = |steps: &[ActionStep]| steps.iter().map(|step| step.text(panel)).collect::<Vec<_>>().join(", ");
        let mut lines = Vec::new();
        if let Some(body) = self
            .notification
            .clone()
            .and_then(|toast| schema::Notification::from(toast).body)
        {
            lines.push(body);
        }
        if !partial.completed.is_empty() {
            lines.push(panel.trans("actions.partial.completed", &[("steps", &list(&partial.completed))]));
        }
        if !partial.incomplete.is_empty() {
            lines.push(panel.trans("actions.partial.incomplete", &[("steps", &list(&partial.incomplete))]));
        }
        let notification = match &self.notification {
            Some(notification) => notification.clone(),
            None => Notification::new(panel.trans("actions.partial.title", &[])),
        };
        Some(notification.body(lines.join(" ")).status(schema::Status::Warning))
    }
}

/// The panel's messages in the request's locale, which a run's toast takes its words from.
pub(crate) trait Translate {
    /// The message of `key`, with its `:name` placeholders replaced.
    fn trans(&self, key: &str, replacements: &[(&str, &dyn std::fmt::Display)]) -> String;
}

impl<U: PanelUser> Translate for AnyPanel<U> {
    fn trans(&self, key: &str, replacements: &[(&str, &dyn std::fmt::Display)]) -> String {
        AnyPanel::trans(self, key, replacements)
    }
}

impl<U: PanelUser, I: PanelId> Translate for Panel<U, I> {
    fn trans(&self, key: &str, replacements: &[(&str, &dyn std::fmt::Display)]) -> String {
        AnyPanel::trans(self, key, replacements)
    }
}

/// `url`, when a run of an action may lead to it: relative, or with one of the schemes that the
/// panel links to. Any other, such as `javascript:`, is a `500`.
fn allowed_url(url: String) -> laravel::Result<String> {
    match crate::url::is_safe_url(&url) {
        true => Ok(url),
        false => Err(laravel::Error::msg(format!(
            "an action can't lead to `{url}`: only to a relative URL, or one whose scheme is http, https, mailto or tel"
        ))),
    }
}

/// `to`, with the query string of `referer` when both are the same page, such as the list, ignoring
/// the origin, which the application's URL may not share with the request's. The redirect keeps
/// `to`'s own path, so a forged `Referer` can't lead elsewhere. It leaves out the `create` and `edit`
/// that open a simple resource's modals, which the run closed, as a delete does its record's.
fn keep_list_query(to: String, referer: Option<&str>) -> String {
    let Some((path, query)) = referer.and_then(|referer| path_and_query(referer).split_once('?')) else {
        return to;
    };
    if path != path_and_query(&to) {
        return to;
    }
    let query = query
        .split('&')
        .filter(|pair| {
            !matches!(
                pair.split_once('=').map_or(*pair, |(name, _)| name),
                "" | "create" | "edit"
            )
        })
        .collect::<Vec<_>>()
        .join("&");
    match query.is_empty() {
        true => to,
        false => format!("{to}?{query}"),
    }
}

/// A URL's path and query, without its scheme, host and fragment.
fn path_and_query(url: &str) -> &str {
    let url = url.split_once('#').map_or(url, |(url, _)| url);
    match url.split_once("://") {
        Some((_, rest)) => rest.find(['/', '?']).map_or("", |start| &rest[start..]),
        None => url,
    }
}

/// The hidden context value that marks the request of a download action's link, whose run answers
/// with the file rather than checking the input for it.
const DOWNLOADING: &str = "halogen.download";

/// Marks the current request as a download action's link, whose run answers with the file.
pub(crate) fn start_download() {
    laravel::context::add_hidden(DOWNLOADING, true);
}

/// Whether the current request is a download action's link.
fn is_downloading() -> bool {
    laravel::context::Context::current().is_some() && laravel::context::get_hidden::<bool>(DOWNLOADING) == Some(true)
}

/// The actions of the resource `R` in one place, such as its rows or a page's header, in the order
/// they show: record actions, groups of them in a dropdown menu, and actions that run on no record.
/// Those that [`in_panel`](Self::in_panel) adds show in one panel only.
pub struct Actions<R: ModelResource> {
    entries: Vec<(Option<PanelKey>, Entry<R>)>,
}

enum Entry<R: ModelResource> {
    Action(Box<RecordAction<R>>),
    Group(ActionGroup<R>),
    RecordLess(Box<RecordLessAction<R::User>>),
}

impl<R: ModelResource> Entry<R> {
    /// The entry's actions that run on a record: itself, or every action of the group, in its
    /// sections or not.
    fn actions(&self) -> Vec<&RecordAction<R>> {
        match self {
            Self::Action(action) => vec![action],
            Self::Group(group) => group.actions(),
            Self::RecordLess(_) => Vec::new(),
        }
    }

    /// The name of each of the entry's actions.
    fn names(&self) -> Vec<&str> {
        match self {
            Self::RecordLess(action) => vec![action.name()],
            entry => entry.actions().into_iter().map(RecordAction::name).collect(),
        }
    }

    fn to_schema(&self) -> schema::ActionItem {
        match self {
            Self::Action(action) => action.localized_schema().into(),
            Self::Group(group) => schema::ActionItem::Group(group.to_schema()),
            Self::RecordLess(action) => action.localized_schema().into(),
        }
    }
}

impl<R: ModelResource> Actions<R> {
    /// No actions.
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    /// Adds the action `A`.
    ///
    /// # Panics
    ///
    /// When the resource has an action of the same name, when `A` takes the name of a built-in action
    /// that it isn't, or when the action's modal can't be submitted: its fields' conditions read one
    /// another in a cycle, or a field is `unique`, which an action's input has no table to check
    /// against.
    pub fn add<A: Action<R>>(self) -> Self {
        self.add_with::<A>(|definition| definition)
    }

    /// Adds the action `A`, with its definition as `configure` changes it, such as a built-in
    /// action's: `actions.add_with::<ViewAction>(|definition| definition.in_modal())`.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does, and when the definition opens a page in a modal for an action
    /// other than `ViewAction`.
    pub fn add_with<A: Action<R>>(mut self, configure: impl FnOnce(Definition<A, R>) -> Definition<A, R>) -> Self {
        assert_new(self.names_in(None), A::NAME);
        self.entries
            .push((None, Entry::Action(Box::new(RecordAction::new::<A>(configure)))));
        self
    }

    /// Adds the URL action `action`, which opens a page rather than running on the server.
    ///
    /// # Panics
    ///
    /// When the resource has an action of the same name, or when `action` has no URL.
    pub fn add_url(mut self, action: UrlAction<R::Model>) -> Self {
        assert_new(self.names_in(None), &action.name);
        self.entries
            .push((None, Entry::Action(Box::new(RecordAction::from_url(action)))));
        self
    }

    /// Adds `group`, whose actions show in one dropdown menu.
    ///
    /// # Panics
    ///
    /// When the resource has an action of the same name as one of the group's.
    pub fn group(mut self, group: ActionGroup<R>) -> Self {
        for action in group.actions() {
            assert_new(self.names_in(None), action.name());
        }
        self.entries.push((None, Entry::Group(group)));
        self
    }

    /// Adds the actions that `actions` adds, to show and run in the panel `P` alone, for a resource
    /// that several panels share and that each shows its own way:
    ///
    /// ```ignore
    /// actions
    ///     .in_panel::<Admin>(|actions| actions.add::<SubmitForReview>())
    ///     .in_panel::<Write>(|actions| {
    ///         actions.add_with::<SubmitForReview>(|action| action.label(Portal::SubmitForReview).button())
    ///     })
    /// ```
    ///
    /// Another panel neither shows them nor runs them: a run posted there is a `404`, as for an action
    /// that the place doesn't have. So one action may be added once for each panel, with a label, an
    /// icon, a color or a visibility of its own in each.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does, when an action of the same name shows in `P` already, and when
    /// `actions` adds an action for another panel with a nested `in_panel`.
    pub fn in_panel<P: PanelId>(mut self, actions: impl FnOnce(Self) -> Self) -> Self {
        let panel = PanelKey::of::<P>();
        for (inner, entry) in actions(Self::new()).entries {
            assert_same_panel(inner, panel);
            for name in entry.names() {
                assert_new(self.names_in(Some(panel)), name);
            }
            self.entries.push((Some(panel), entry));
        }
        self
    }

    /// The names of the actions that show in `panel` too, or of every action without one.
    fn names_in(&self, panel: Option<PanelKey>) -> impl Iterator<Item = &str> {
        self.entries
            .iter()
            .filter(move |(other, _)| overlaps(*other, panel))
            .flat_map(|(_, entry)| entry.names())
    }

    /// The entries that the panel serving the request shows, or every entry outside a panel's request.
    fn shown(&self) -> impl Iterator<Item = &Entry<R>> {
        self.entries
            .iter()
            .filter(|(panel, _)| shows_in(*panel))
            .map(|(_, entry)| entry)
    }

    /// Adds the resource action `A`, which runs on no record.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    pub fn add_resource_action<A: ResourceAction<R>>(self) -> Self {
        self.add_record_less(RecordLessAction::resource::<A, R>())
    }

    /// Adds the export that the resource's `fn export` configures, which downloads the records that
    /// the list's search, filters, tab and sort select. Only the list's header and the table's
    /// toolbar may show it: the panel fails to boot when another place does, or when the resource
    /// has no `fn export`.
    ///
    /// # Panics
    ///
    /// When the place shows the export already.
    pub fn add_export(self) -> Self {
        self.add_record_less(RecordLessAction::builtin(BuiltinActionName::Export))
    }

    /// Adds the import that the resource's `fn import` configures, whose dialog writes records from a
    /// CSV file. Only the list's header and the table's toolbar may show it, as
    /// [`add_export`](Self::add_export) says of the export.
    ///
    /// # Panics
    ///
    /// When the place shows the import already.
    pub fn add_import(self) -> Self {
        self.add_record_less(RecordLessAction::builtin(BuiltinActionName::Import))
    }

    fn add_record_less(mut self, action: RecordLessAction<R::User>) -> Self {
        assert_new(self.names_in(None), action.name());
        self.entries.push((None, Entry::RecordLess(Box::new(action))));
        self
    }

    /// The actions as the place shows them, such as the table's `recordActions`, with every field of
    /// their modals.
    pub fn to_schema(&self) -> Vec<schema::ActionItem> {
        self.shown().map(Entry::to_schema).collect()
    }

    /// The actions as `user` sees them, which the pages receive: their modals without the fields that
    /// `visible_to` hides from the user, and with those that `editable_by` keeps them from changing
    /// read-only.
    pub async fn to_schema_for(&self, user: &R::User) -> laravel::Result<Vec<schema::ActionItem>> {
        let mut items = Vec::with_capacity(self.entries.len());
        for entry in self.shown() {
            if let Entry::RecordLess(action) = entry {
                items.push(action.schema_for(user).await?.into());
                continue;
            }
            let mut item = entry.to_schema();
            for (action, schema) in entry.actions().into_iter().zip(item.actions_mut()) {
                *schema = action.schema_for(user).await?;
            }
            items.push(item);
        }
        Ok(items)
    }

    /// The action named `name`, which runs on a record on the server, or the footer action that its modal
    /// offers, named after it as `publish.schedule-post`. A name that no such action has, such as a
    /// URL action's, is a `404`.
    pub fn find(&self, name: &str) -> laravel::Result<&RecordAction<R>> {
        let mut path = name.split('.');
        let first = path.next().unwrap_or_default();
        let action = self
            .actions()
            .find(|action| action.name() == first && matches!(action.kind, Kind::Run(..)))
            .ok_or_else(|| laravel::abort(404))?;
        path.try_fold(action, |action, footer| action.footer(footer))
    }

    /// What the modal of the action named `name` shows of `record` to `user`, which the page loads
    /// as the `actionModal` prop when it opens: the input its fields start from, with the labels of
    /// the records that its relationship selects choose, its heading and description, and its
    /// content's entries. `attributes` is the record as its model serializes it.
    ///
    /// A footer action, named after its parent as `publish.schedule-post`, starts from what its
    /// [`FooterAction::fill`] reads of `input`, the parent's input, which is validated first: an
    /// invalid one is the `422` that a run would get. Each action on the way must be one that the
    /// record offers the user, or the modal is the `403` that a run would get.
    pub async fn modal(
        &self,
        user: &R::User,
        record: &R::Model,
        attributes: &Value,
        name: &str,
        input: Option<Map<String, Value>>,
        relationships: &Relationships<'_, R::User>,
    ) -> laravel::Result<schema::ActionModal> {
        let (parent, footer) = match name.rsplit_once('.') {
            Some((parent, footer)) => (Some(parent), footer),
            None => (None, name),
        };
        let attributes = attributes.as_object().cloned().unwrap_or_default();
        let Some(parent) = parent else {
            let action = self.find(name)?;
            action.authorize(user, record).await?;
            return action.modal(user, record, &attributes, None, relationships).await;
        };
        let mut path = String::new();
        for segment in parent.split('.') {
            path = if path.is_empty() {
                segment.to_owned()
            } else {
                format!("{path}.{segment}")
            };
            self.find(&path)?.authorize(user, record).await?;
        }
        let (parent, action) = (self.find(parent)?, self.find(name)?);
        action.authorize(user, record).await?;
        let fill = parent
            .footer_fill(footer, user, record, input.unwrap_or_default(), relationships)
            .await?;
        action.modal(user, record, &attributes, Some(fill), relationships).await
    }

    /// The rules of the file field at `path` of the modal of the action named `name`, for which `user`
    /// uploads a file on `record`. The action, and each action on the way to a footer action such as
    /// `publish.schedule-post`, must be one that the record offers the user, as for its
    /// [`modal`](Self::modal): a `403` otherwise, and a `404` for a path that names no file field.
    pub async fn upload(
        &self,
        user: &R::User,
        record: &R::Model,
        name: &str,
        path: &str,
    ) -> laravel::Result<FileRules> {
        let mut prefix = String::new();
        for segment in name.split('.') {
            prefix = if prefix.is_empty() {
                segment.to_owned()
            } else {
                format!("{prefix}.{segment}")
            };
            self.find(&prefix)?.authorize(user, record).await?;
        }
        let Kind::Run(runner, _) = &self.find(name)?.kind else {
            return Err(laravel::abort(404));
        };
        runner.upload_rules(user, path).await
    }

    /// What each action is on `record` for `user`, by name, as the page receives it beside the
    /// record: the actions that the record hides are left out, and so are the actions that run on no
    /// record and that the user may not run.
    pub async fn states(
        &self,
        user: &R::User,
        record: &R::Model,
    ) -> laravel::Result<BTreeMap<String, schema::RecordActionState>> {
        let mut states = self.record_less_states(user).await?;
        for action in self.actions() {
            if let Some(state) = action.record_state(user, record).await? {
                states.insert(action.name().to_owned(), state);
            }
        }
        Ok(states)
    }

    /// Whether an action of the place runs on the record as the user saw it (see
    /// [`ActionDefinition::requires_version`]), so that its state carries the record's version.
    pub fn requires_version(&self) -> bool {
        self.actions().any(RecordAction::requires_version)
    }

    /// Adds `version`, the record's version as the page shows it, to the `states` of the actions
    /// that require it, which [`states`](Self::states) gave, so that their runs send it back.
    pub fn with_version(&self, states: &mut BTreeMap<String, schema::RecordActionState>, version: &Value) {
        for action in self.actions().filter(|action| action.requires_version) {
            if let Some(state) = states.get_mut(action.name()) {
                state.version = Some(version.clone());
            }
        }
    }

    /// What each action that runs on no record is for `user`, by name, as a page without a record,
    /// such as the list, receives it: those that the user may not run are left out.
    pub async fn record_less_states(
        &self,
        user: &R::User,
    ) -> laravel::Result<BTreeMap<String, schema::RecordActionState>> {
        record_less_states(self.record_less(), user).await
    }

    /// The action named `name` that runs on no record and on the server. Any other name, such as a
    /// record action's or the export's, is a `404`.
    pub fn find_record_less(&self, name: &str) -> laravel::Result<&RecordLessAction<R::User>> {
        find_record_less(self.record_less(), name)
    }

    /// The names of the actions that run on a record, which a page without one, such as the list,
    /// can't show.
    pub fn record_action_names(&self) -> Vec<&str> {
        self.actions().map(RecordAction::name).collect()
    }

    /// The names of the actions that run on no record, which a row can't show.
    pub fn record_less_names(&self) -> Vec<&str> {
        self.record_less().map(RecordLessAction::name).collect()
    }

    /// Whether the place shows the built-in action `name`, such as the export.
    pub fn has_builtin(&self, name: BuiltinActionName) -> bool {
        self.shown()
            .flat_map(Entry::names)
            .any(|action| action == name.as_str())
    }

    /// Every action that runs on a record, in groups or not.
    fn actions(&self) -> impl Iterator<Item = &RecordAction<R>> {
        self.shown().flat_map(Entry::actions)
    }

    /// Every action that runs on no record.
    fn record_less(&self) -> impl Iterator<Item = &RecordLessAction<R::User>> {
        self.shown().filter_map(|entry| match entry {
            Entry::RecordLess(action) => Some(&**action),
            _ => None,
        })
    }
}

/// Asserts that no action of `names` is named `name`, so that each name finds one action.
fn assert_new<'a>(mut names: impl Iterator<Item = &'a str>, name: &str) {
    assert!(names.all(|other| other != name), "the action `{name}` is added twice");
}

/// Whether an entry of a place that shows in `panel`, or in every panel without one, shows in the
/// panel that serves the request, or served the request that dispatched the current job. Outside a
/// panel's request every entry shows, as the panel's boot checks each.
pub(crate) fn shows_in(panel: Option<PanelKey>) -> bool {
    let Some(panel) = panel else {
        return true;
    };
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden::<String>(crate::panel::CURRENT))
        .is_none_or(|current| current == panel.name)
}

/// Whether two entries of a place, each shown in one panel or in every panel, show in one panel
/// together, where their names must differ.
pub(crate) fn overlaps(first: Option<PanelKey>, second: Option<PanelKey>) -> bool {
    first.is_none() || second.is_none() || first == second
}

/// Asserts that an entry that `in_panel::<P>` adds, which a nested `in_panel` may have given the
/// panel `inner`, shows in `panel`.
pub(crate) fn assert_same_panel(inner: Option<PanelKey>, panel: PanelKey) {
    if let Some(inner) = inner.filter(|inner| *inner != panel) {
        panic!(
            "`in_panel::<{}>` adds an action that `in_panel::<{}>` shows in another panel",
            panel.name, inner.name
        );
    }
}

/// The states of `actions`, which run on no record, for `user`, by name: those that the user may not
/// run are left out.
async fn record_less_states<'a, U: Send + Sync + 'static>(
    actions: impl Iterator<Item = &'a RecordLessAction<U>>,
    user: &U,
) -> laravel::Result<BTreeMap<String, schema::RecordActionState>> {
    let mut states = BTreeMap::new();
    for action in actions {
        if let Some(state) = action.page_state(user).await? {
            states.insert(action.name().to_owned(), state);
        }
    }
    Ok(states)
}

/// The action of `actions` named `name` that runs on the server, or a `404`.
fn find_record_less<'a, U: Send + Sync + 'static>(
    mut actions: impl Iterator<Item = &'a RecordLessAction<U>>,
    name: &str,
) -> laravel::Result<&'a RecordLessAction<U>> {
    actions
        .find(|action| action.name() == name && !action.is_builtin())
        .ok_or_else(|| laravel::abort(404))
}

impl<R: ModelResource> Default for Actions<R> {
    fn default() -> Self {
        Self::new()
    }
}

/// An action that [`Actions::add`] or [`Actions::add_url`] registered, with its type erased.
pub struct RecordAction<R: ModelResource> {
    schema: schema::Action,
    /// The trigger's label, which each request words in its locale.
    label: Option<Label>,
    visible: Option<Box<RecordFn<R::Model>>>,
    disabled: Option<Box<RecordFn<R::Model>>>,
    authorization: Authorization,
    per_record: PerRecord<R::Model>,
    rate_limit: Option<RateLimit>,
    fill: Option<Box<FillFn<R>>>,
    record_modal: RecordModal<R::Model>,
    /// The field of the action's input that receives the selected records' route keys.
    selected_records: Option<&'static str>,
    kind: Kind<R>,
    /// Whether the action answers with a file (see [`ActionDefinition::downloads`]).
    downloads: bool,
    /// What the built-in [`ReplicateAction`]'s copy leaves out and changes, which only it has.
    replica: Option<Replica<R::Model>>,
    /// Whether a run carries the record's version (see [`ActionDefinition::requires_version`]).
    requires_version: bool,
    /// Whether the run's toast offers to undo it (see [`ActionDefinition::undoable`]).
    undoable: bool,
    /// Whether the action runs on the queue (see [`ActionDefinition::queued`]).
    queued: bool,
    /// The write that [`EditAction::using`] or [`DeleteAction::using`] puts in place of the model's.
    write: Option<builtin::ReplacedWrite<R>>,
}

/// The input, as JSON, that a record action's modal opens with on a record, for a user.
type FillFn<R> = dyn Fn(&Model<R>, &User<R>) -> laravel::Result<Value> + Send + Sync;

/// What an action does: run on the server, or open a URL. A built-in action that runs, such as
/// `EditAction`, may open its page for a record instead.
enum Kind<R: ModelResource> {
    Run(Box<dyn Runner<R>>, Option<Box<UrlFn<R::Model>>>),
    Url(Box<UrlFn<R::Model>>),
}

/// Whether a record offers an action to a user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionState {
    /// The row offers the action.
    Enabled,
    /// The row shows the action, disabled, with the tooltip that tells why.
    Disabled {
        /// Why the action is disabled, if the row says.
        tooltip: Option<String>,
    },
    /// The row shows the action, whose trigger shows the policy's denial as a toast rather than
    /// running it (see [`ActionDefinition::authorization_notification`]).
    Denied {
        /// Why the user may not run the action.
        message: String,
    },
    /// The row doesn't show the action.
    Hidden,
}

impl<R: ModelResource> RecordAction<R> {
    fn new<A: Action<R>>(configure: impl FnOnce(Definition<A, R>) -> Definition<A, R>) -> Self {
        assert_not_builtin::<A>(A::NAME);
        let mut definition = configure(A::definition(ActionDefinition::new()));
        check_modal(A::NAME, definition.form.as_ref());
        assert!(
            !definition.in_modal || TypeId::of::<A>() == TypeId::of::<ViewAction>(),
            "the action `{}` can't open in a modal: only `ViewAction` has a page to show in one",
            A::NAME,
        );
        let fill = definition
            .fill
            .take()
            .map(|fill| erase_fill::<R, A::Input>(A::NAME, fill));
        assert_queueable(A::NAME, &definition);
        let record_modal = std::mem::take(&mut definition.record_modal);
        let per_record = std::mem::take(&mut definition.per_record);
        assert!(
            !definition.atomic && definition.titles.is_empty(),
            "the action `{}` runs on one record: only a bulk action is atomic or has its toast's titles",
            A::NAME,
        );
        let replica = std::mem::take(&mut definition.replica);
        let replica = match TypeId::of::<A>() == TypeId::of::<ReplicateAction>() {
            true => Some(replica),
            false => {
                assert!(
                    !replica.is_set(),
                    "the action `{}` makes no copy: only `ReplicateAction` has excluded attributes or mutates its data",
                    A::NAME,
                );
                None
            }
        };
        let selected_records = definition.selected_records.take();
        let write = definition.write.take().map(builtin::ReplacedWrite::new::<A>);
        let footers: Vec<Footer<R, A::Input>> = std::mem::take(&mut definition.footers)
            .into_iter()
            .map(|entry| {
                *entry.footer.downcast().unwrap_or_else(|_| {
                    panic!(
                        "the footer action `{}` of `{}` is an action of another resource",
                        entry.name,
                        A::NAME
                    )
                })
            })
            .collect();
        let width = definition.modal.width();
        let label = definition.trigger_label();
        let mut schema = definition.to_schema(A::NAME);
        schema.modal_content = record_modal.content_schema();
        schema.has_record_modal = fill.is_some() || record_modal.is_set();
        schema.extra_footer_actions = footers.iter().map(|footer| footer.action.schema.clone()).collect();
        schema.modal_width = width.or_else(|| schema.default_modal_width());
        schema.selected_records_field = selected_records.map(str::to_owned);
        let runner = Box::new(Typed::<A, R> {
            form: definition.form,
            footers,
            action: PhantomData,
        });
        Self {
            schema,
            label,
            visible: definition.visible,
            disabled: definition.disabled,
            authorization: definition.authorization,
            per_record,
            rate_limit: definition.rate_limit,
            fill,
            record_modal,
            selected_records,
            kind: Kind::Run(runner, definition.url),
            downloads: definition.downloads,
            replica,
            requires_version: definition.requires_version,
            undoable: definition.undoable,
            queued: definition.queued,
            write,
        }
    }

    fn from_url(action: UrlAction<R::Model>) -> Self {
        assert_not_builtin::<UrlAction<R::Model>>(&action.name);
        let schema = action.to_schema();
        let label = action.trigger_label();
        let url = action.url.unwrap_or_else(|| {
            panic!(
                "the URL action `{}` has no URL: give it one with `.url(|record| ..)`",
                action.name
            )
        });
        Self {
            schema,
            label,
            visible: action.visible,
            disabled: None,
            authorization: Authorization::default(),
            per_record: PerRecord::default(),
            rate_limit: None,
            fill: None,
            record_modal: RecordModal::default(),
            selected_records: None,
            kind: Kind::Url(url),
            downloads: false,
            replica: None,
            requires_version: false,
            undoable: false,
            queued: false,
            write: None,
        }
    }

    /// The action's wire name, such as `publish`.
    pub fn name(&self) -> &str {
        &self.schema.name
    }

    /// The field of the action's input that receives the route keys of the table's selected
    /// records, when its definition [`access_selected_records`](ActionDefinition::access_selected_records).
    /// The resource's `run_action` narrows the keys that a run sends in it to the records of its
    /// query scope before it runs the action.
    pub fn selected_records_field(&self) -> Option<&'static str> {
        self.selected_records
    }

    /// The action's schema as every record shows it, with its label in the request's locale.
    fn localized_schema(&self) -> schema::Action {
        definition::localized(self.schema.clone(), self.label.as_ref())
    }

    /// The action's label in the request's locale.
    fn label_text(&self) -> String {
        self.label
            .as_ref()
            .map_or_else(|| self.schema.label.clone(), Label::text)
    }

    /// The action's schema, with its modal and its footer actions' as `user` may see them.
    fn schema_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, schema::Action> {
        Box::pin(async move {
            let mut schema = self.localized_schema();
            if let Kind::Run(runner, _) = &self.kind {
                schema.schema = runner.modal_for(user).await?;
                for (footer, action) in schema.extra_footer_actions.iter_mut().zip(runner.footers()) {
                    *footer = action.schema_for(user).await?;
                }
            }
            Ok(schema)
        })
    }

    /// The footer action named `name` that the action's modal offers. Any other name is a `404`.
    fn footer(&self, name: &str) -> laravel::Result<&Self> {
        match &self.kind {
            Kind::Run(runner, _) => runner.footers().into_iter().find(|footer| footer.name() == name),
            Kind::Url(_) => None,
        }
        .ok_or_else(|| laravel::abort(404))
    }

    /// The input, as JSON, that the footer action named `name` opens with on `record`, from `input`,
    /// this action's input, once it is valid.
    async fn footer_fill(
        &self,
        name: &str,
        user: &R::User,
        record: &R::Model,
        input: Map<String, Value>,
        relationships: &Relationships<'_, R::User>,
    ) -> laravel::Result<Value> {
        match &self.kind {
            Kind::Run(runner, _) => runner.footer_fill(name, user, record, input, relationships).await,
            Kind::Url(_) => Err(laravel::abort(404)),
        }
    }

    /// What the action's modal shows of `record` to `user`, starting from `fill` when it is given, or
    /// else from the action's own [`fill`](ActionDefinition::fill) (see [`Actions::modal`]). The
    /// fill's values are those its fields show, without the fields that `user` may not see.
    async fn modal(
        &self,
        user: &R::User,
        record: &R::Model,
        attributes: &Map<String, Value>,
        fill: Option<Value>,
        relationships: &Relationships<'_, R::User>,
    ) -> laravel::Result<schema::ActionModal> {
        let Kind::Run(runner, _) = &self.kind else {
            return Err(laravel::abort(404));
        };
        let mut modal = schema::ActionModal::default();
        let fill = match fill {
            Some(fill) => Some(fill),
            None => self.fill.as_ref().map(|fill| fill(record, user)).transpose()?,
        };
        if let Some(fill) = fill {
            let values = match runner.shown_fill(user, fill).await? {
                Value::Object(values) => values,
                _ => Map::new(),
            };
            let components = self.schema.schema.as_deref().unwrap_or_default();
            modal.option_labels = relationships.labels(user, components, &values).await?;
            modal.fill = Some(values);
        }
        self.record_modal.apply(&mut modal, user, record, attributes).await?;
        Ok(modal)
    }

    /// Whether `record` offers the action to `user`: hidden when its `visible` closure says so, or
    /// when `authorize` denies, unless the action shows the denial as a tooltip or a notification
    /// and the denial has a message; disabled when its `disabled` closure says so. A URL action is
    /// hidden on the records that it gives no URL that it may open.
    pub async fn state(&self, user: &R::User, record: &R::Model) -> laravel::Result<ActionState> {
        if !self.is_visible(record) {
            return Ok(ActionState::Hidden);
        }
        let runner = match &self.kind {
            Kind::Run(runner, _) => runner,
            Kind::Url(url) => {
                return Ok(match safe_url(url, record) {
                    Some(_) => ActionState::Enabled,
                    None => ActionState::Hidden,
                });
            }
        };
        let access = runner.authorize(user, record).await?;
        if !access.allowed() {
            return Ok(match (self.authorization.denied, self.authorization.message(access)) {
                (Denied::Tooltip, Some(message)) => ActionState::Disabled { tooltip: Some(message) },
                (Denied::Notification, Some(message)) => ActionState::Denied { message },
                _ => ActionState::Hidden,
            });
        }
        Ok(match self.is_disabled(record) {
            true => ActionState::Disabled { tooltip: None },
            false => ActionState::Enabled,
        })
    }

    /// The action under the toast of a run that it undoes (see [`ActionResult::undo`]), which runs it
    /// on `record` as the record's own trigger does, under its label: none unless `record` offers it
    /// to `user`.
    ///
    /// # Errors
    ///
    /// Fails for an action that collects input or opens a URL, which a toast can't run, and when the
    /// resource's URLs do.
    pub async fn undo_offer(&self, user: &R::User, record: &R::Model) -> laravel::Result<Option<NotificationAction>> {
        if self.schema.schema.is_some() || !matches!(self.kind, Kind::Run(_, None)) {
            return Err(laravel::Error::msg(format!(
                "the action `{}` undoes a run from its toast, which can't open a modal or a page",
                self.name()
            )));
        }
        if self.state(user, record).await? != ActionState::Enabled {
            return Ok(None);
        }
        let url = format!(
            "{}/actions/{}",
            R::record_url(record, crate::resource::RecordPage::View)?,
            self.name()
        );
        Ok(Some(NotificationAction::undo_run(self.label_text(), self.name(), url)))
    }

    /// What the action is on `record` for `user`, as the page receives it: `None` when the record
    /// hides it, and the URL of a URL action or of a built-in action that opens a page. A disabled
    /// action has no URL, so that its trigger can't open the page.
    pub async fn record_state(
        &self,
        user: &R::User,
        record: &R::Model,
    ) -> laravel::Result<Option<schema::RecordActionState>> {
        let mut state = match self.state(user, record).await? {
            ActionState::Hidden => return Ok(None),
            ActionState::Disabled { tooltip } => schema::RecordActionState {
                disabled: true,
                tooltip,
                ..schema::RecordActionState::default()
            },
            ActionState::Denied { message } => schema::RecordActionState {
                authorization_notification: Some(message),
                ..schema::RecordActionState::default()
            },
            ActionState::Enabled => schema::RecordActionState {
                url: match &self.kind {
                    Kind::Url(url) | Kind::Run(_, Some(url)) => safe_url(url, record),
                    Kind::Run(_, None) => None,
                },
                ..schema::RecordActionState::default()
            },
        };
        self.per_record.apply(record, &mut state);
        Ok(Some(state))
    }

    /// Checks that `record` offers the action to `user`. A request for an action that the record
    /// hides or disables is a `403`, with the message of `authorize`'s denial. A URL action has no
    /// endpoint: a request for one is a `404`.
    pub async fn authorize(&self, user: &R::User, record: &R::Model) -> laravel::Result<()> {
        let Kind::Run(runner, _) = &self.kind else {
            return Err(laravel::abort(404));
        };
        if !self.is_visible(record) || self.is_disabled(record) {
            return Err(laravel::abort(403));
        }
        runner.authorize(user, record).await?.authorize()
    }

    /// Validates `input` against the action's modal, checks its relationship selects against
    /// `relationships`, decodes it into the action's input and runs the action on `record`. The
    /// selected records' keys in `input`, for an action that reads them, pass as they are, so the
    /// caller narrows them to its scope first. Call [`authorize`](Self::authorize) first.
    ///
    /// A download action's run, outside its download's link, stops once the input is valid, with
    /// the [pending download](ActionResult::is_pending_download) that the link runs with. So does a
    /// queued action's outside its job, with the [pending run](ActionResult::is_pending_queue) that
    /// the job runs with.
    ///
    /// The run stores the uploads that the modal's file fields submit, and returns them with the
    /// result: the caller commits them once its write transaction commits, as a save does, or
    /// discards them when the write fails. A run that fails discards them itself.
    pub async fn run(
        &self,
        user: &R::User,
        record: &mut R::Model,
        mut input: Map<String, Value>,
        relationships: &Relationships<'_, R::User>,
    ) -> laravel::Result<(ActionResult, StoredFiles)> {
        let Kind::Run(runner, _) = &self.kind else {
            return Err(laravel::abort(404));
        };
        if self.replica.is_some() {
            return Err(laravel::Error::msg(
                "a `ReplicateAction` runs through its resource, which creates the copy",
            ));
        }
        let selected = self.selected_records.map(|field| {
            let keys = input.remove(field).unwrap_or_else(|| Value::Array(Vec::new()));
            (field, keys)
        });
        if self.downloads && !is_downloading() {
            runner.check(user, input.clone(), relationships).await?;
            if let Some((field, keys)) = selected {
                input.insert(field.to_owned(), keys);
            }
            return Ok((ActionResult::pending_download(input), StoredFiles::default()));
        }
        if self.queued && !queued::is_running() {
            runner.check(user, input.clone(), relationships).await?;
            if let Some((field, keys)) = selected {
                input.insert(field.to_owned(), keys);
            }
            let label = self.label_text();
            return Ok((ActionResult::pending_queue(input, label), StoredFiles::default()));
        }
        if self.undoable {
            undo::collect();
        }
        runner.run(user, record, input, selected, relationships).await
    }

    /// Whether a run carries the record's version as the page or the row showed it (see
    /// [`ActionDefinition::requires_version`]).
    pub fn requires_version(&self) -> bool {
        self.requires_version
    }

    /// What the copy of the built-in [`ReplicateAction`] leaves out and changes, which its
    /// resource creates through the create form, rather than [`run`](Self::run).
    pub fn replica(&self) -> Option<&Replica<R::Model>> {
        self.replica.as_ref()
    }

    /// The update that [`EditAction::using`] puts in place of the model's, which the resource's
    /// write path calls when the action edits in a modal.
    pub fn save_using(&self) -> Option<&SaveUsing<R::Model, R::User>> {
        match &self.write {
            Some(builtin::ReplacedWrite::Save(using)) => Some(using),
            _ => None,
        }
    }

    /// The delete that [`DeleteAction::using`] puts in place of the model's, which the resource's
    /// write path calls rather than [`run`](Self::run).
    pub fn delete_using(&self) -> Option<&DeleteUsing<R::Model, R::User>> {
        match &self.write {
            Some(builtin::ReplacedWrite::Delete(using)) => Some(using),
            _ => None,
        }
    }

    fn is_visible(&self, record: &R::Model) -> bool {
        self.visible.as_ref().is_none_or(|visible| visible(record))
    }

    fn is_disabled(&self, record: &R::Model) -> bool {
        self.disabled.as_ref().is_some_and(|disabled| disabled(record))
    }
}

impl<R: ModelResource<User: PanelUser>> RecordAction<R> {
    /// Refuses a run of an action that requires the record's version when `sent`, the version that
    /// the page showed, isn't `current`, the locked record's: a `409` whose message, "The post
    /// changed since you opened it.", names the record by `model_label`, and which the page shows as
    /// a danger toast. A run that sends no version, or of an action that requires none, passes.
    pub async fn check_version(
        &self,
        sent: Option<&str>,
        current: Option<&Value>,
        model_label: &str,
    ) -> laravel::Result<()> {
        let (true, Some(sent)) = (self.requires_version, sent) else {
            return Ok(());
        };
        if current.is_some_and(|current| version_text(current) == sent) {
            return Ok(());
        }
        let panel = crate::panel::current::<R::User>().await?;
        Err(laravel::abort_with(
            409,
            panel.trans("actions.changed_since_opened", &[("label", &model_label)]),
        ))
    }

    /// Counts a run by `user` on the record whose route key is `key`, of the resource `slug`, against
    /// the action's [`rate_limit`](ActionDefinition::rate_limit). A run over it is a `429`.
    /// A download action counts the run of its download's link, which runs it, rather than the request
    /// that checks it, and a queued action the request that queues it, rather than its job. A run that
    /// [requires a password confirmation](ActionDefinition::requires_password_confirmation) the user
    /// hasn't given recently is a `423`.
    pub async fn throttle(&self, user: &R::User, slug: &str, key: &str) -> laravel::Result<()> {
        confirmation::require::<R::User>(&self.schema, Some((slug, key))).await?;
        if (self.downloads && !is_downloading()) || (self.queued && queued::is_running()) {
            return Ok(());
        }
        throttle(self.rate_limit.as_ref(), user, &format!("{slug}|{}|{key}", self.name())).await
    }
}

/// A record's version token (D24) as a run sends it back: an integer as its digits, and a time as
/// its text.
pub(crate) fn version_text(version: &Value) -> String {
    match version {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// Counts a run of an action by `user` against its `rate_limit`, under the panel, the user and
/// `scope`, which names the resource, the action and its records. A run over the limit is a `429`
/// with the action's [`rate_limited_notification`](ActionDefinition::rate_limited_notification), or
/// else the toast that [`throttle`](crate::http::throttle) answers it with. A Precognition request
/// runs nothing, so it isn't counted: the Precognition middleware's own throttle bounds it.
async fn throttle<U: PanelUser>(rate_limit: Option<&RateLimit>, user: &U, scope: &str) -> laravel::Result<()> {
    let (Some(rate_limit), None) = (rate_limit, Precognition::current()) else {
        return Ok(());
    };
    let (path, actor) = crate::macro_support::origin(user)?;
    let key = format!("halogen.action:{path}|{scope}|{actor}");
    let Some(notification) = &rate_limit.notification else {
        let panel = crate::panel::current::<U>().await?;
        return crate::http::throttle(&panel, &key, rate_limit.limit).await;
    };
    let Err(too_many) = rate_limit::attempt(&key, rate_limit.limit).await? else {
        return Ok(());
    };
    notification(too_many.retry_after()).send()?;
    Err(too_many.into())
}

/// The typed half of a [`RecordAction`]: the action's own `authorize` and `handle`.
trait Runner<R: ModelResource>: Send + Sync {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access>;

    fn modal_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Option<Vec<schema::Component>>>;

    /// `fill` as the modal's fields show it to `user`: each value after its field's `format_state`,
    /// without the fields that the user may not see.
    fn shown_fill<'a>(&'a self, user: &'a R::User, fill: Value) -> BoxFuture<'a, Value>;

    /// The actions that the modal's footer offers.
    fn footers(&self) -> Vec<&RecordAction<R>>;

    fn footer_fill<'a>(
        &'a self,
        name: &'a str,
        user: &'a R::User,
        record: &'a R::Model,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, Value>;

    /// Validates `input`, as a run does, without running the action.
    fn check<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, ()>;

    /// Runs the action with `input`, and with `selected`, the field of the input that receives the
    /// selected records' keys and those keys, for an action that reads them, with the uploads that
    /// the run stored, which the caller commits.
    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: Map<String, Value>,
        selected: Option<(&'static str, Value)>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, (ActionResult, StoredFiles)>;

    /// The rules of the modal's file field at `path`, for which `user` uploads a file.
    fn upload_rules<'a>(&'a self, user: &'a R::User, path: &'a str) -> BoxFuture<'a, FileRules>;
}

struct Typed<A: Action<R>, R: ModelResource> {
    form: Option<Form<A::Input>>,
    footers: Vec<Footer<R, A::Input>>,
    action: PhantomData<fn() -> (A, R)>,
}

impl<A: Action<R>, R: ModelResource> Runner<R> for Typed<A, R> {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user, record))
    }

    fn modal_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(modal_for(self.form.as_ref(), user))
    }

    fn shown_fill<'a>(&'a self, user: &'a R::User, fill: Value) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let Some(form) = &self.form else {
                return Ok(Value::Object(Map::new()));
            };
            let mut fill = form.format_states(fill)?;
            if let Value::Object(values) = &mut fill {
                form.access(user).await?.hide_in(values);
            }
            Ok(fill)
        })
    }

    fn footers(&self) -> Vec<&RecordAction<R>> {
        self.footers.iter().map(|footer| &footer.action).collect()
    }

    fn footer_fill<'a>(
        &'a self,
        name: &'a str,
        user: &'a R::User,
        record: &'a R::Model,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let footer = self
                .footers
                .iter()
                .find(|footer| footer.action.name() == name)
                .ok_or_else(|| laravel::abort(404))?;
            let input = validate::<A::Input, _>(self.form.as_ref(), user, input, relationships).await?;
            (footer.fill)(record, user, input)
        })
    }

    fn check<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            validate::<A::Input, _>(self.form.as_ref(), user, input, relationships).await?;
            Ok(())
        })
    }

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: Map<String, Value>,
        selected: Option<(&'static str, Value)>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, (ActionResult, StoredFiles)> {
        Box::pin(async move {
            let mut values = validated(self.form.as_ref(), user, input, relationships).await?;
            let files = store_modal_files(self.form.as_ref(), &mut values, relationships).await?;
            if let Some((field, keys)) = selected {
                values.insert(field.to_owned(), keys);
            }
            let ran = match A::Input::decode(values) {
                Ok(input) => A::handle(record, user, input).await,
                Err(error) => Err(error),
            };
            match ran {
                Ok(result) => Ok((result, files)),
                Err(error) => {
                    files.discard().await;
                    Err(error)
                }
            }
        })
    }

    fn upload_rules<'a>(&'a self, user: &'a R::User, path: &'a str) -> BoxFuture<'a, FileRules> {
        Box::pin(modal_upload_rules(self.form.as_ref(), user, path))
    }
}

/// Checks that the modal `form` of the action `name` can be submitted.
///
/// # Panics
///
/// When its fields' conditions read one another in a cycle, or a field is `unique`, which an
/// action's input has no table to check against.
fn check_modal<I: 'static>(name: &str, form: Option<&Form<I>>) {
    let Some(form) = form else {
        return;
    };
    if let Err(error) = form.check(&[]) {
        panic!("the action `{name}`'s modal: {error}");
    }
    let owner = format!("the action `{name}`'s modal");
    if let Some(problem) = live_fields_problem(form, &owner).or_else(|| form_action::form_actions_problem(form, &owner))
    {
        panic!("{problem}");
    }
    if let Some(field) = form.fields().find(|field| field.is_unique()) {
        panic!(
            "the action `{name}` can't check that `{}` is unique: an action's input has no table",
            field.name(),
        );
    }
}

/// The fields of the modal `form` as `user` may see them (see [`Form::schema_for`]).
async fn modal_for<I: 'static, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
) -> laravel::Result<Option<Vec<schema::Component>>> {
    match form {
        Some(form) => Ok(Some(form.schema_for(user).await?.0.components)),
        None => Ok(None),
    }
}

/// Validates `input` against the modal's `form`, as a create form validates `user`'s input, with
/// each repeater and builder item's own rules, checks that its relationship selects choose records
/// that `relationships` offer, and decodes what the form writes into the action's input. Without a
/// modal, the input is empty.
///
/// A Precognition request (D29), which a wizard's "Next" and a footer action send, stops here once
/// the input is valid, with the `204` that the endpoint answers, so that the action never runs. It
/// validates only the fields that it names, when it names some.
async fn validate<I: Input, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    input: Map<String, Value>,
    relationships: &Relationships<'_, U>,
) -> laravel::Result<I> {
    I::decode(validated(form, user, input, relationships).await?)
}

/// The values that [`validate`] decodes into the action's input, once they are valid.
async fn validated<I: Input, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    input: Map<String, Value>,
    relationships: &Relationships<'_, U>,
) -> laravel::Result<Map<String, Value>> {
    let Some(form) = form else {
        Precognition::stop()?;
        return Ok(Map::new());
    };
    let precognition = Precognition::current();
    let only = |result| match &precognition {
        Some(precognition) => precognition.only_errors(result),
        None => result,
    };
    let access = form.access(user).await?;
    let (states, mut values) = form.resolve(Operation::Create, input, None, &access, &[])?;
    let rules = laravel::validation::Rules::new();
    let unique = |_| -> laravel::validation::Rule { unreachable!("`Actions::add` rejects a unique field") };
    only(
        form.validate_resolved(Operation::Create, &states, &mut values, &access, rules, unique)
            .await,
    )?;
    only(relationships.check(user, &form.to_schema().components, &values).await)?;
    Precognition::stop()?;
    Ok(values)
}

/// Stores the uploads that the modal `form`'s file fields submit in `values`, its validated input, for
/// the action that `relationships` names, as a save stores its form's (see
/// [`FileUpload`](crate::form::FileUpload)). The run commits them once the action succeeds.
///
/// A modal with file fields whose run takes no uploads, such as a relation manager's, fails: its
/// fields upload nothing, so the files that it submits can't be ones that the user uploaded.
async fn store_modal_files<I: 'static, U: 'static>(
    form: Option<&Form<I>>,
    values: &mut Map<String, Value>,
    relationships: &Relationships<'_, U>,
) -> laravel::Result<StoredFiles> {
    let Some(form) = form.filter(|form| has_uploads(form)) else {
        return Ok(StoredFiles::default());
    };
    let target = relationships.upload_target().ok_or_else(|| {
        laravel::Error::msg("this action's modal uploads files, which only a resource's or a page's actions take")
    })?;
    store_files(form, target, values, None, None).await
}

/// The rules of the file field at `path` of the modal `form`, for which `user` uploads a file: a
/// `404` without such a field, and a `403` when `visible_to` or `editable_by` keeps it from the user.
async fn modal_upload_rules<I: 'static, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    path: &str,
) -> laravel::Result<FileRules> {
    let form = form.ok_or_else(|| laravel::abort(404))?;
    let fields: Vec<_> = form.fields().collect();
    upload_rules(&fields, &form.access(user).await?, path, Operation::Create)
}

/// Validates `input` against the modal `form`, as [`validate`] does, and stores the uploads that its
/// file fields submit, for an action that runs on no record: its run commits the files once it
/// succeeds, and discards them when it fails.
async fn validate_with_files<I: Input, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    input: Map<String, Value>,
    relationships: &Relationships<'_, U>,
) -> laravel::Result<(I, StoredFiles)> {
    let mut values = validated(form, user, input, relationships).await?;
    let files = store_modal_files(form, &mut values, relationships).await?;
    match I::decode(values) {
        Ok(input) => Ok((input, files)),
        Err(error) => {
            files.discard().await;
            Err(error)
        }
    }
}

/// Panics when the modal `form` of the action `name`, which runs where nothing takes uploads, such as
/// a bulk action or the user menu's, has a file field.
#[track_caller]
fn assert_no_uploads<I: 'static>(name: &str, form: Option<&Form<I>>, place: &str) {
    if form.is_some_and(|form| has_uploads(form)) {
        panic!("the action `{name}` can't upload files: {place} take no uploads, only a resource's and a page's do");
    }
}

/// `fill`, which only a record action whose resource's user is `U` takes, with its user's type
/// checked once, at boot.
///
/// # Panics
///
/// When `fill` takes another user than the resource's.
fn erase_fill<R: ModelResource, I: Input>(name: &str, fill: Fill<R::Model, I>) -> Box<FillFn<R>> {
    assert!(
        fill.user == TypeId::of::<R::User>(),
        "the action `{name}`'s `fill` takes a `{}`, but its resource's user is a `{}`",
        fill.user_type,
        std::any::type_name::<R::User>(),
    );
    let fill = fill.fill;
    Box::new(move |record, user| {
        let input = fill(record, user).ok_or_else(|| laravel::abort(500))?;
        Ok(serde_json::to_value(input)?)
    })
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::input::decode_input;
    use super::*;
    use crate::form::TextInput;
    use crate::resource::{RecordAbility, RecordPage};
    use crate::{Color, Icon};

    /// Runs a future that never waits, as these actions and their validation don't.
    fn ready<F: Future>(future: F) -> F::Output {
        match pin!(future).as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    /// The panel's English messages that a run's toast takes, with their placeholders replaced.
    struct Keys;

    impl Translate for Keys {
        fn trans(&self, key: &str, replacements: &[(&str, &dyn std::fmt::Display)]) -> String {
            let message = match key {
                "actions.partial.title" => "Partly done",
                "actions.partial.completed" => "Done: :steps.",
                "actions.partial.incomplete" => "Not done: :steps.",
                "actions.partial.step_because" => ":label (:reason)",
                other => other,
            };
            crate::i18n::replace(message, replacements)
        }
    }

    #[test]
    fn a_partial_run_shows_a_warning_that_lists_what_it_did_and_did_not() {
        let partial = ActionResult::partial(
            ["Emailed the readers"],
            [ActionStep::new("Posted to the partner feed").reason("the feed is down")],
        );
        assert!(partial.is_partial());
        assert_eq!(
            partial.toast(&Keys),
            Some(
                Notification::new("Partly done")
                    .body("Done: Emailed the readers. Not done: Posted to the partner feed (the feed is down).")
                    .status(schema::Status::Warning)
            )
        );

        let titled = ActionResult::partial(Vec::<ActionStep>::new(), ["Archived the drafts"])
            .or_notify(|| Notification::new("Issue sent").body("To 12 readers."));
        assert_eq!(
            titled.toast(&Keys),
            Some(
                Notification::new("Issue sent")
                    .body("To 12 readers. Not done: Archived the drafts.")
                    .status(schema::Status::Warning)
            )
        );
        assert_eq!(
            ActionResult::success("Published.").toast(&Keys),
            Some(Notification::new("Published.").status(schema::Status::Success))
        );
    }

    #[test]
    fn a_result_carries_its_data_beside_its_toast() {
        #[derive(Serialize)]
        struct Published {
            at: &'static str,
        }
        let result = ActionResult::success("Published.").data(Published { at: "2026-12-06" });
        assert_eq!(result.data_value().unwrap(), Some(&json!({ "at": "2026-12-06" })));
        assert_eq!(ActionResult::none().data_value().unwrap(), None);

        struct Broken;
        impl Serialize for Broken {
            fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("no"))
            }
        }
        let broken = ActionResult::success("Published.").data(Broken);
        assert!(broken.data_value().is_err());
        assert!(
            broken.respond(&Keys, None).is_err(),
            "a run whose data doesn't serialize fails"
        );
    }

    #[test]
    fn a_result_shows_its_toast_with_the_status_its_constructor_names() {
        let success = ActionResult::success("Published.");
        assert_eq!(
            success.notification,
            Some(Notification::new("Published.").status(schema::Status::Success))
        );
        assert_eq!(success.redirect, None);

        let persistent = Notification::new("Refused.").body("The service is down.").persistent();
        let danger = ActionResult::danger(persistent.clone()).redirect("/admin/issues");
        assert_eq!(danger.notification, Some(persistent.status(schema::Status::Danger)));
        assert_eq!(danger.redirect, Some(Redirect::Visit("/admin/issues".into())));

        let info = Notification::new("No redirect.");
        assert_eq!(ActionResult::notify(info.clone()).notification, Some(info));
        let none = ActionResult::none();
        assert!(none.notification.is_none() && none.redirect.is_none() && none.download.is_none());
    }

    #[test]
    fn a_redirect_goes_elsewhere_or_opens_a_new_tab() {
        let external = ActionResult::none().redirect_external("https://pay.example.com/invoices/1");
        assert_eq!(
            external.redirect,
            Some(Redirect::External("https://pay.example.com/invoices/1".into()))
        );
        let tab = ActionResult::none().redirect("/admin/posts/1").open_in_new_tab();
        assert_eq!(tab.redirect, Some(Redirect::NewTab("/admin/posts/1".into())));
        assert_eq!(ActionResult::none().open_in_new_tab().redirect, None);
    }

    #[test]
    fn a_redirect_to_a_script_url_is_refused() {
        for url in [
            "javascript:alert(1)",
            " JavaScript:alert(1)",
            "data:text/html,<script>",
            "vbscript:x",
        ] {
            let error = ActionResult::none()
                .redirect_external(url)
                .respond(&Keys, None)
                .expect_err(url);
            assert_eq!(
                error.status(),
                laravel::http::StatusCode::INTERNAL_SERVER_ERROR,
                "{url}"
            );
            assert!(
                ActionResult::none()
                    .redirect(url)
                    .open_in_new_tab()
                    .respond(&Keys, None)
                    .is_err(),
                "{url}"
            );
        }
        for url in ["https://pay.example.com/1", "/admin/posts", "mailto:editor@example.com"] {
            assert_eq!(allowed_url(url.to_owned()).unwrap(), url);
        }
    }

    #[test]
    fn a_download_streams_its_file_as_an_attachment() {
        use laravel::http::IntoResponse;

        let rows = laravel::stream::iter(["date,fee\n", "2026-11-01,120\n"]);
        let mut result = ActionResult::download(Download::stream("statement.csv", rows));
        let response = result.take_download().expect("a download").into_response();
        let disposition = response.headers()["content-disposition"].to_str().unwrap();
        assert!(
            disposition.starts_with("attachment") && disposition.contains("statement.csv"),
            "{disposition}"
        );
        assert_eq!(response.headers()["content-type"], "text/csv");

        let download = ActionResult::download(Download::new("statement.csv", "date,fee\n"));
        assert!(
            download.respond(&Keys, None).is_err(),
            "only a download action's link answers with a file"
        );
        let visit = ActionResult::download(Download::new("statement.csv", "date,fee\n")).into_visit(&Keys);
        assert!(visit.is_err());
    }

    #[test]
    fn a_redirect_to_the_list_keeps_the_query_of_the_list_it_came_from() {
        let list = || "http://localhost/admin/posts".to_owned();
        let kept = |referer: &str| keep_list_query(list(), Some(referer));
        assert_eq!(
            kept("http://localhost/admin/posts?page=2"),
            format!("{}?page=2", list())
        );
        assert_eq!(
            kept("https://app.test/admin/posts?search=a#top"),
            format!("{}?search=a", list())
        );
        assert_eq!(kept("/admin/posts?search=a"), format!("{}?search=a", list()));
        assert_eq!(
            kept("http://localhost/admin/posts?search=a&edit=12"),
            format!("{}?search=a", list())
        );
        for referer in [
            "http://localhost/admin/posts?create=1",
            "http://localhost/admin/posts",
            "http://localhost/admin/posts?",
            "http://localhost/admin/posts/1/edit?tab=2",
            "http://localhost/admin/posts-archive?page=2",
            "http://localhost?admin/posts",
        ] {
            assert_eq!(kept(referer), list(), "{referer}");
        }
        assert_eq!(keep_list_query(list(), None), list());
    }

    #[derive(Clone)]
    struct Note {
        title: String,
    }

    struct Notes;

    impl ModelResource for Notes {
        type Model = Note;
        type User = ();

        async fn check(_user: &(), note: &Note, ability: RecordAbility) -> laravel::Result<Access> {
            Ok(match (ability, note.title.as_str()) {
                (RecordAbility::Delete, "kept") => Access::deny("Kept notes stay."),
                _ => Access::allow(),
            })
        }

        async fn check_create(_user: &()) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        fn index_url() -> laravel::Result<String> {
            Ok("/notes".into())
        }

        fn record_url(note: &Note, page: RecordPage) -> laravel::Result<String> {
            Ok(match page {
                RecordPage::Edit => format!("/notes/{}/edit", note.title),
                RecordPage::View => format!("/notes/{}", note.title),
            })
        }

        async fn delete(_user: &(), _note: &Note) -> laravel::Result<()> {
            Ok(())
        }
    }

    struct Publish;

    impl ActionName for Publish {
        const NAME: &'static str = "publish";
    }

    #[derive(Serialize, Deserialize)]
    struct PublishInput {
        note: String,
    }

    impl Input for PublishInput {
        fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
            decode_input(values, &[])
        }
    }

    impl PublishInput {
        const NOTE: InputField<Self, String> = InputField::new("note");
    }

    impl Action<Notes> for Publish {
        type Input = PublishInput;

        fn definition(definition: ActionDefinition<Note, PublishInput>) -> ActionDefinition<Note, PublishInput> {
            definition
                .requires_confirmation()
                .schema((TextInput::new(PublishInput::NOTE).required().max_length(10),))
                .visible(|note| note.title != "hidden")
                .disabled(|note| note.title == "locked")
        }

        async fn authorize(_user: &(), note: &Note) -> laravel::Result<Access> {
            Ok(match note.title.as_str() {
                "theirs" => Access::deny("Not yours."),
                _ => Access::allow(),
            })
        }

        async fn handle(note: &mut Note, _user: &(), input: PublishInput) -> laravel::Result<ActionResult> {
            note.title = input.note;
            Ok(ActionResult::none())
        }
    }

    struct Archive;

    impl ActionName for Archive {
        const NAME: &'static str = "archive";
    }

    impl Action<Notes> for Archive {
        type Input = ();

        fn definition(definition: ActionDefinition<Note>) -> ActionDefinition<Note> {
            definition.label("Put away").authorization_tooltip()
        }

        async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
            Ok(Access::deny("Archived notes stay."))
        }

        async fn handle(_note: &mut Note, _user: &(), _input: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }

    fn note(title: &str) -> Note {
        Note { title: title.into() }
    }

    fn actions() -> Actions<Notes> {
        Actions::new().add::<Publish>().add::<Archive>()
    }

    fn input(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    #[test]
    fn actions_are_the_table_record_actions() {
        let schema = serde_json::to_value(actions().to_schema()).unwrap();
        assert_eq!(schema[0]["name"], json!("publish"));
        assert_eq!(schema[0]["label"], json!("Publish"));
        assert_eq!(schema[0]["requiresConfirmation"], json!(true));
        assert_eq!(schema[0]["schema"][0]["name"], json!("note"));
        assert_eq!(
            schema[1],
            json!({ "name": "archive", "label": "Put away", "requiresConfirmation": false })
        );
    }

    #[test]
    #[should_panic(expected = "the action `publish` is added twice")]
    fn an_action_is_added_once() {
        let _ = Actions::<Notes>::new().add::<Publish>().add::<Publish>();
    }

    #[test]
    fn an_unknown_action_is_not_found() {
        let actions = actions();
        assert_eq!(
            actions.find("unpublish").err().map(|error| error.status().as_u16()),
            Some(404)
        );
    }

    #[test]
    fn a_record_offers_an_action_that_its_closures_and_policy_allow() {
        let actions = actions();
        let (publish, archive) = (actions.find("publish").unwrap(), actions.find("archive").unwrap());
        let state = |action: &RecordAction<Notes>, title: &str| ready(action.state(&(), &note(title))).unwrap();
        assert_eq!(state(publish, "mine"), ActionState::Enabled);
        assert_eq!(state(publish, "hidden"), ActionState::Hidden);
        assert_eq!(state(publish, "theirs"), ActionState::Hidden);
        assert_eq!(state(publish, "locked"), ActionState::Disabled { tooltip: None });
        assert_eq!(
            state(archive, "mine"),
            ActionState::Disabled {
                tooltip: Some("Archived notes stay.".into())
            }
        );

        let denial = |title: &str| ready(publish.authorize(&(), &note(title))).err();
        assert!(denial("mine").is_none());
        for title in ["hidden", "theirs", "locked"] {
            assert_eq!(denial(title).map(|error| error.status().as_u16()), Some(403), "{title}");
        }
        assert_eq!(denial("theirs").unwrap().to_string(), "Not yours.");
    }

    #[test]
    fn a_run_validates_and_decodes_the_input() {
        let actions = actions();
        let publish = actions.find("publish").unwrap();
        let mut record = note("mine");
        for invalid in [json!({ "note": "far too long" }), json!({})] {
            let error = ready(publish.run(&(), &mut record, input(invalid), &Relationships::none())).unwrap_err();
            assert_eq!(error.status().as_u16(), 422);
        }
        assert_eq!(record.title, "mine");

        let _ = ready(publish.run(
            &(),
            &mut record,
            input(json!({ "note": "Done", "extra": 1 })),
            &Relationships::none(),
        ))
        .unwrap();
        assert_eq!(record.title, "Done");
    }

    struct Tidy;

    impl ActionName for Tidy {
        const NAME: &'static str = "tidy";
    }

    impl ResourceAction<Notes> for Tidy {
        type Input = PublishInput;

        fn definition(definition: ActionDefinition<(), PublishInput>) -> ActionDefinition<(), PublishInput> {
            definition
                .label("Tidy up")
                .schema((TextInput::new(PublishInput::NOTE).required(),))
        }

        async fn authorize(_user: &()) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(_user: &(), input: PublishInput) -> laravel::Result<ActionResult> {
            Ok(ActionResult::success(input.note))
        }
    }

    struct Sweep;

    impl ActionName for Sweep {
        const NAME: &'static str = "sweep";
    }

    impl ResourceAction<Notes> for Sweep {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition.authorization_tooltip()
        }

        async fn authorize(_user: &()) -> laravel::Result<Access> {
            Ok(Access::deny("Nothing to sweep."))
        }

        async fn handle(_user: &(), _input: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }

    #[test]
    fn a_resource_action_runs_on_no_record_beside_the_record_actions() {
        let actions = Actions::<Notes>::new()
            .add::<Archive>()
            .add_resource_action::<Tidy>()
            .add_resource_action::<Sweep>();
        let schema = serde_json::to_value(actions.to_schema()).unwrap();
        assert_eq!(schema[1]["name"], json!("tidy"));
        assert_eq!(schema[1]["label"], json!("Tidy up"));
        assert_eq!(schema[1]["isResourceAction"], json!(true));
        assert!(schema[0].get("isResourceAction").is_none());
        assert_eq!(actions.record_action_names(), ["archive"]);
        assert_eq!(actions.record_less_names(), ["tidy", "sweep"]);

        // The record's states hold the record-less actions' too, as the edit and View pages show both.
        let states = ready(actions.states(&(), &note("mine"))).unwrap();
        assert_eq!(states["tidy"], schema::RecordActionState::default());
        assert_eq!(states["sweep"].tooltip.as_deref(), Some("Nothing to sweep."));
        assert!(states["sweep"].disabled);

        assert_eq!(
            actions.find("tidy").err().map(|error| error.status().as_u16()),
            Some(404)
        );
        assert_eq!(
            actions
                .find_record_less("archive")
                .err()
                .map(|error| error.status().as_u16()),
            Some(404)
        );
        let tidy = actions.find_record_less("tidy").unwrap();
        let error = ready(tidy.run(&(), input(json!({})), &Relationships::none())).unwrap_err();
        assert_eq!(error.status().as_u16(), 422);
        let ran = ready(tidy.run(&(), input(json!({ "note": "Swept" })), &Relationships::none())).unwrap();
        assert_eq!(ran.notification, ActionResult::success("Swept").notification);

        let sweep = actions.find_record_less("sweep").unwrap();
        let denial = ready(sweep.authorize(&())).unwrap_err();
        assert_eq!(
            (denial.status().as_u16(), denial.to_string()),
            (403, "Nothing to sweep.".into())
        );
    }

    #[test]
    #[should_panic(expected = "the action `tidy` is added twice")]
    fn a_resource_action_is_added_once() {
        let _ = Actions::<Notes>::new()
            .add_resource_action::<Tidy>()
            .add_resource_action::<Tidy>();
    }

    #[test]
    fn the_export_and_the_import_are_placed_as_actions_and_run_at_their_own_endpoints() {
        let actions = Actions::<Notes>::new().add_import().add_export();
        let schema = serde_json::to_value(actions.to_schema()).unwrap();
        assert_eq!(
            schema,
            json!([
                { "name": "import", "label": "Import", "requiresConfirmation": false, "isResourceAction": true },
                { "name": "export", "label": "Export", "requiresConfirmation": false, "isResourceAction": true },
            ])
        );
        assert!(actions.has_builtin(BuiltinActionName::Export));
        assert!(!Actions::<Notes>::new().has_builtin(BuiltinActionName::Export));
        assert_eq!(ready(actions.record_less_states(&())).unwrap().len(), 2);
        assert_eq!(
            actions
                .find_record_less("export")
                .err()
                .map(|error| error.status().as_u16()),
            Some(404)
        );

        let toolbar = BulkActions::<Notes>::new()
            .add_export()
            .add_resource_action::<Tidy>()
            .add::<DeleteBulkAction>();
        assert!(toolbar.has_builtin(BuiltinActionName::Export));
        assert!(toolbar.find_record_less("tidy").is_ok());
        assert_eq!(
            toolbar.find("tidy").err().map(|error| error.status().as_u16()),
            Some(404)
        );
        assert_eq!(
            ready(toolbar.record_less_states(&()))
                .unwrap()
                .keys()
                .collect::<Vec<_>>(),
            ["export", "tidy"]
        );
    }

    fn view() -> UrlAction<Note> {
        UrlAction::new("View on blog")
            .url(|note: &Note| (note.title != "draft").then(|| format!("/blog/{}", note.title)))
            .open_url_in_new_tab()
    }

    fn grouped() -> Actions<Notes> {
        Actions::new()
            .add::<Archive>()
            .group(ActionGroup::new().label("More").add::<Publish>().add_url(view()))
    }

    #[test]
    fn a_group_shows_its_actions_in_one_menu() {
        let schema = serde_json::to_value(grouped().to_schema()).unwrap();
        assert_eq!(schema[0]["name"], json!("archive"));
        assert_eq!(schema[1]["label"], json!("More"));
        assert_eq!(schema[1]["group"][0]["name"], json!("publish"));
        assert_eq!(schema[1]["group"][1]["name"], json!("view-on-blog"));
        assert_eq!(schema[1]["group"][1]["shouldOpenUrlInNewTab"], json!(true));
    }

    #[test]
    #[should_panic(expected = "the action `publish` is added twice")]
    fn a_grouped_action_is_added_once() {
        let _ = Actions::<Notes>::new()
            .add::<Publish>()
            .group(ActionGroup::new().add::<Publish>());
    }

    #[test]
    #[should_panic(expected = "the URL action `view-on-blog` has no URL")]
    fn a_url_action_has_a_url() {
        let _ = Actions::<Notes>::new().add_url(UrlAction::new("View on blog"));
    }

    #[test]
    fn a_url_action_has_no_endpoint() {
        let actions = grouped();
        assert!(actions.find("publish").is_ok());
        assert_eq!(
            actions.find("view-on-blog").err().map(|error| error.status().as_u16()),
            Some(404)
        );
    }

    #[test]
    fn each_record_gets_the_state_of_the_actions_it_shows() {
        let actions = grouped();
        let states = |title: &str| serde_json::to_value(ready(actions.states(&(), &note(title))).unwrap()).unwrap();
        assert_eq!(
            states("mine"),
            json!({
                "archive": { "disabled": true, "tooltip": "Archived notes stay." },
                "publish": {},
                "view-on-blog": { "url": "/blog/mine" },
            })
        );
        assert_eq!(
            states("draft"),
            json!({
                "archive": { "disabled": true, "tooltip": "Archived notes stay." },
                "publish": {},
            })
        );
        assert_eq!(
            states("hidden"),
            json!({
                "archive": { "disabled": true, "tooltip": "Archived notes stay." },
                "view-on-blog": { "url": "/blog/hidden" },
            })
        );
    }

    struct Edit;

    impl ActionName for Edit {
        const NAME: &'static str = "edit";
    }

    impl Action<Notes> for Edit {
        type Input = ();

        fn definition(definition: ActionDefinition<Note>) -> ActionDefinition<Note> {
            definition
        }

        async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(_note: &mut Note, _user: &(), _input: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }

    #[test]
    #[should_panic(expected = "the action `edit` takes the name of a built-in action")]
    fn an_action_does_not_take_a_builtin_name() {
        let _ = Actions::<Notes>::new().add::<Edit>();
    }

    #[test]
    #[should_panic(expected = "the action `view` takes the name of a built-in action")]
    fn a_url_action_does_not_take_a_builtin_name() {
        let _ = Actions::<Notes>::new().add_url(UrlAction::new("View").url(|_: &Note| None::<String>));
    }

    #[test]
    fn the_builtin_page_actions_open_their_pages() {
        let actions = Actions::<Notes>::new().add::<EditAction>().add::<ViewAction>();
        let schema = serde_json::to_value(actions.to_schema()).unwrap();
        assert_eq!(
            schema[0],
            json!({ "name": "edit", "label": "Edit", "icon": "pencil", "requiresConfirmation": false })
        );
        assert_eq!(schema[1]["name"], json!("view"));

        let states = |title: &str| serde_json::to_value(ready(actions.states(&(), &note(title))).unwrap()).unwrap();
        assert_eq!(
            states("mine"),
            json!({
                "edit": { "url": "/notes/mine/edit" },
                "view": { "url": "/notes/mine" },
            })
        );

        let edit = actions.find("edit").unwrap();
        let (result, _) = ready(edit.run(&(), &mut note("mine"), Map::new(), &Relationships::none())).unwrap();
        assert_eq!(result.redirect, Some(Redirect::Visit("/notes/mine/edit".into())));
    }

    #[test]
    fn a_modal_shows_each_user_the_fields_they_may_see_and_change() {
        fn nobody(_: &()) -> bool {
            false
        }
        let hidden = Actions::<Notes>::new().add_with::<Publish>(|definition| {
            definition.schema((TextInput::new(PublishInput::NOTE).visible_to(nobody),))
        });
        assert_eq!(
            serde_json::to_value(hidden.to_schema()).unwrap()[0]["schema"][0]["name"],
            json!("note")
        );
        let schema = serde_json::to_value(ready(hidden.to_schema_for(&())).unwrap()).unwrap();
        assert_eq!(schema[0]["schema"], json!([]));

        let locked = Actions::<Notes>::new().group(ActionGroup::new().add_with::<Publish>(|definition| {
            definition.schema((TextInput::new(PublishInput::NOTE).editable_by(nobody),))
        }));
        let schema = serde_json::to_value(ready(locked.to_schema_for(&())).unwrap()).unwrap();
        assert_eq!(schema[0]["group"][0]["schema"][0]["readOnly"], json!(true));
    }

    #[test]
    fn a_disabled_page_action_has_no_url() {
        let actions = Actions::<Notes>::new()
            .add_with::<EditAction>(|definition| definition.disabled(|note| note.title == "locked"));
        let states = |title: &str| serde_json::to_value(ready(actions.states(&(), &note(title))).unwrap()).unwrap();
        assert_eq!(states("mine"), json!({ "edit": { "url": "/notes/mine/edit" } }));
        assert_eq!(states("locked"), json!({ "edit": { "disabled": true } }));
    }

    #[test]
    fn view_shows_the_record_in_a_modal_when_asked() {
        let actions = Actions::<Notes>::new()
            .add_with::<ViewAction>(|definition| definition.in_modal())
            .group(ActionGroup::new().add::<EditAction>());
        let schema = serde_json::to_value(actions.to_schema()).unwrap();
        assert_eq!(schema[0]["inModal"], json!(true));
        assert!(schema[1]["group"][0].get("inModal").is_none());
    }

    #[test]
    #[should_panic(expected = "the action `publish` can't open in a modal")]
    fn only_view_opens_in_a_modal() {
        let _ = Actions::<Notes>::new().add_with::<Publish>(|definition| definition.in_modal());
    }

    struct RenameSelected;

    impl ActionName for RenameSelected {
        const NAME: &'static str = "rename-selected";
    }

    #[derive(Serialize, Deserialize)]
    struct RenameInput {
        title: String,
    }

    impl Input for RenameInput {
        fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
            decode_input(values, &[])
        }
    }

    impl RenameInput {
        const TITLE: InputField<Self, String> = InputField::new("title");
    }

    impl BulkAction<Notes> for RenameSelected {
        type Input = RenameInput;

        fn definition(definition: ActionDefinition<Note, RenameInput>) -> ActionDefinition<Note, RenameInput> {
            definition
                .schema((TextInput::new(RenameInput::TITLE).required(),))
                .visible(|note| note.title != "hidden")
                .deselect_records_after_completion()
        }

        async fn authorize(_user: &(), note: &Note) -> laravel::Result<Access> {
            Ok(match note.title.as_str() {
                "theirs" => Access::deny("Not yours."),
                _ => Access::allow(),
            })
        }

        async fn handle(note: &mut Note, _user: &(), input: &RenameInput) -> laravel::Result<()> {
            note.title.clone_from(&input.title);
            Ok(())
        }
    }

    fn bulk_actions() -> BulkActions<Notes> {
        BulkActions::new().add::<RenameSelected>().add::<DeleteBulkAction>()
    }

    #[test]
    fn bulk_actions_are_the_table_toolbar_actions() {
        let schema = serde_json::to_value(bulk_actions().to_schema()).unwrap();
        assert_eq!(schema[0]["name"], json!("rename-selected"));
        assert_eq!(schema[0]["schema"][0]["name"], json!("title"));
        assert_eq!(schema[0]["deselectRecordsAfterCompletion"], json!(true));
        assert!(schema[0].get("queued").is_none());
        assert_eq!(schema[1]["name"], json!("delete"));
        assert_eq!(schema[1]["label"], json!("Delete"));
        assert_eq!(schema[1]["deselectRecordsAfterCompletion"], json!(true));
    }

    #[test]
    fn a_bulk_action_group_shows_its_actions_in_one_menu() {
        let actions = BulkActions::<Notes>::new().group(
            BulkActionGroup::new()
                .label("More")
                .add::<RenameSelected>()
                .add::<DeleteBulkAction>(),
        );
        let schema = serde_json::to_value(actions.to_schema()).unwrap();
        assert_eq!(schema[0]["label"], json!("More"));
        assert_eq!(schema[0]["group"][0]["name"], json!("rename-selected"));
        assert_eq!(schema[0]["group"][1]["name"], json!("delete"));
        assert!(actions.find("rename-selected").is_ok());
        assert_eq!(
            ready(actions.allowed(&(), &note("mine"))).unwrap(),
            ["rename-selected", "delete"]
        );
    }

    #[test]
    #[should_panic(expected = "the bulk action `delete` is added twice")]
    fn a_grouped_bulk_action_is_added_once() {
        let _ = BulkActions::<Notes>::new()
            .add::<DeleteBulkAction>()
            .group(BulkActionGroup::new().add::<DeleteBulkAction>());
    }

    #[test]
    #[should_panic(expected = "the bulk action `rename-selected` is added twice")]
    fn a_bulk_action_is_added_once() {
        let _ = BulkActions::<Notes>::new()
            .add::<RenameSelected>()
            .add::<RenameSelected>();
    }

    #[test]
    fn a_record_allows_the_bulk_actions_that_its_closures_and_policy_allow() {
        let actions = bulk_actions();
        let allowed = |title: &str| ready(actions.allowed(&(), &note(title))).unwrap();
        assert_eq!(allowed("mine"), ["rename-selected", "delete"]);
        assert_eq!(allowed("hidden"), ["delete"]);
        assert_eq!(allowed("theirs"), ["delete"]);
        assert_eq!(allowed("kept"), ["rename-selected"]);
        assert_eq!(
            actions
                .find("publish-selected")
                .err()
                .map(|error| error.status().as_u16()),
            Some(404)
        );
    }

    #[test]
    fn a_bulk_run_validates_its_input_once_and_runs_on_each_record() {
        let actions = bulk_actions();
        let rename = actions.find("rename-selected").unwrap();
        let error = ready(rename.prepare(&(), Map::new(), &Relationships::none()))
            .err()
            .unwrap();
        assert_eq!(error.status().as_u16(), 422);

        let run = ready(rename.prepare(&(), input(json!({ "title": "Done" })), &Relationships::none())).unwrap();
        let mut notes = [note("a"), note("b")];
        for note in &mut notes {
            ready(run.run(&(), note)).unwrap();
        }
        assert!(notes.iter().all(|note| note.title == "Done"));
    }

    struct Rename;

    impl ActionName for Rename {
        const NAME: &'static str = "rename";
    }

    impl Action<Notes> for Rename {
        type Input = PublishInput;

        fn definition(definition: ActionDefinition<Note, PublishInput>) -> ActionDefinition<Note, PublishInput> {
            definition
                .schema((TextInput::new(PublishInput::NOTE).required().max_length(10),))
                .fill(|note: &Note, _: &()| PublishInput {
                    note: note.title.clone(),
                })
                .modal_heading_with(|note| format!("Rename {}", note.title))
                .extra_footer_action::<Duplicate>()
        }

        async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(note: &mut Note, _user: &(), input: PublishInput) -> laravel::Result<ActionResult> {
            note.title = input.note;
            Ok(ActionResult::none())
        }
    }

    struct Duplicate;

    impl ActionName for Duplicate {
        const NAME: &'static str = "duplicate";
    }

    #[derive(Serialize, Deserialize)]
    struct DuplicateInput {
        title: String,
    }

    impl Input for DuplicateInput {
        fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
            decode_input(values, &[])
        }
    }

    impl DuplicateInput {
        const TITLE: InputField<Self, String> = InputField::new("title");
    }

    impl Action<Notes> for Duplicate {
        type Input = DuplicateInput;

        fn definition(definition: ActionDefinition<Note, DuplicateInput>) -> ActionDefinition<Note, DuplicateInput> {
            definition.schema((TextInput::new(DuplicateInput::TITLE).required(),))
        }

        async fn authorize(_user: &(), note: &Note) -> laravel::Result<Access> {
            Ok(match note.title.as_str() {
                "sealed" => Access::deny("Sealed notes stay single."),
                _ => Access::allow(),
            })
        }

        async fn handle(note: &mut Note, _user: &(), input: DuplicateInput) -> laravel::Result<ActionResult> {
            note.title = input.title;
            Ok(ActionResult::none())
        }
    }

    impl FooterAction<PublishInput> for Duplicate {
        type Resource = Notes;

        fn fill(note: &Note, _user: &(), rename: PublishInput) -> DuplicateInput {
            DuplicateInput {
                title: format!("{} of {}", rename.note, note.title),
            }
        }
    }

    fn renames() -> Actions<Notes> {
        Actions::new().add::<Rename>()
    }

    fn opened(name: &str, title: &str, parent: Option<Value>) -> laravel::Result<schema::ActionModal> {
        let record = note(title);
        let attributes = json!({ "title": title });
        ready(renames().modal(
            &(),
            &record,
            &attributes,
            name,
            parent.map(input),
            &Relationships::none(),
        ))
    }

    #[test]
    fn a_modal_that_depends_on_its_record_says_so_and_offers_its_footer_actions() {
        let schema = serde_json::to_value(renames().to_schema()).unwrap();
        assert_eq!(schema[0]["hasRecordModal"], json!(true));
        assert_eq!(schema[0]["extraFooterActions"][0]["name"], json!("duplicate"));
        assert_eq!(schema[0]["extraFooterActions"][0]["hasRecordModal"], json!(true));
        assert_eq!(schema[0]["extraFooterActions"][0]["schema"][0]["name"], json!("title"));
        assert_eq!(
            serde_json::to_value(actions().to_schema()).unwrap()[0].get("hasRecordModal"),
            None
        );
    }

    #[test]
    fn a_modal_opens_with_its_fill_and_heading_for_the_record() {
        let modal = opened("rename", "draft", None).unwrap();
        assert_eq!(modal.fill, Some(input(json!({ "note": "draft" }))));
        assert_eq!(modal.heading.as_deref(), Some("Rename draft"));
        assert_eq!(modal.description, None);
    }

    #[test]
    fn a_footer_action_opens_from_its_parents_valid_input() {
        let modal = opened("rename.duplicate", "draft", Some(json!({ "note": "Copy" }))).unwrap();
        assert_eq!(modal.fill, Some(input(json!({ "title": "Copy of draft" }))));

        let status = |result: laravel::Result<schema::ActionModal>| result.err().map(|error| error.status().as_u16());
        assert_eq!(status(opened("rename.duplicate", "draft", Some(json!({})))), Some(422));
        assert_eq!(
            status(opened(
                "rename.duplicate",
                "draft",
                Some(json!({ "note": "far too long" }))
            )),
            Some(422)
        );
        assert_eq!(
            status(opened("rename.duplicate", "sealed", Some(json!({ "note": "Copy" })))),
            Some(403)
        );
        assert_eq!(status(opened("rename.unknown", "draft", None)), Some(404));
        assert_eq!(status(opened("unknown.duplicate", "draft", None)), Some(404));
    }

    #[test]
    fn a_footer_action_runs_at_its_parents_endpoint_under_its_own_authorization() {
        let actions = renames();
        let duplicate = actions.find("rename.duplicate").unwrap();
        assert_eq!(duplicate.name(), "duplicate");
        let mut record = note("draft");
        let _ = ready(duplicate.run(
            &(),
            &mut record,
            input(json!({ "title": "Copy" })),
            &Relationships::none(),
        ))
        .unwrap();
        assert_eq!(record.title, "Copy");
        let denial = ready(duplicate.authorize(&(), &note("sealed"))).unwrap_err();
        assert_eq!(denial.to_string(), "Sealed notes stay single.");
    }

    #[test]
    fn steps_lay_the_modal_out_as_a_wizard_that_a_run_validates_whole() {
        struct Rewrite;

        impl ActionName for Rewrite {
            const NAME: &'static str = "rewrite";
        }

        impl Action<Notes> for Rewrite {
            type Input = PublishInput;

            fn definition(definition: ActionDefinition<Note, PublishInput>) -> ActionDefinition<Note, PublishInput> {
                definition.steps([crate::form::Step::new("Note")
                    .schema((TextInput::new(PublishInput::NOTE).required().max_length(10),))])
            }

            async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            async fn handle(note: &mut Note, _user: &(), input: PublishInput) -> laravel::Result<ActionResult> {
                note.title = input.note;
                Ok(ActionResult::none())
            }
        }

        let actions = Actions::<Notes>::new().add::<Rewrite>();
        let schema = serde_json::to_value(actions.to_schema()).unwrap();
        assert_eq!(schema[0]["schema"][0]["component"], json!("Wizard"));
        assert_eq!(schema[0]["schema"][0]["children"][0]["label"], json!("Note"));
        let rewrite = actions.find("rewrite").unwrap();
        let mut record = note("draft");
        let error = ready(rewrite.run(&(), &mut record, Map::new(), &Relationships::none())).unwrap_err();
        assert_eq!(error.status().as_u16(), 422);
        let _ = ready(rewrite.run(
            &(),
            &mut record,
            input(json!({ "note": "Done" })),
            &Relationships::none(),
        ))
        .unwrap();
        assert_eq!(record.title, "Done");
    }

    #[test]
    #[should_panic(expected = "the action `rename`'s `fill` takes a `u8`, but its resource's user is a `()`")]
    fn a_fill_takes_the_resources_user() {
        struct Misfilled;

        impl ActionName for Misfilled {
            const NAME: &'static str = "rename";
        }

        impl Action<Notes> for Misfilled {
            type Input = PublishInput;

            fn definition(definition: ActionDefinition<Note, PublishInput>) -> ActionDefinition<Note, PublishInput> {
                definition
                    .schema((TextInput::new(PublishInput::NOTE),))
                    .fill(|note: &Note, _: &u8| PublishInput {
                        note: note.title.clone(),
                    })
            }

            async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            async fn handle(_note: &mut Note, _user: &(), _input: PublishInput) -> laravel::Result<ActionResult> {
                Ok(ActionResult::none())
            }
        }

        let _ = Actions::<Notes>::new().add::<Misfilled>();
    }

    struct Pin;

    impl ActionName for Pin {
        const NAME: &'static str = "pin";
    }

    impl Action<Notes> for Pin {
        type Input = ();

        fn definition(definition: ActionDefinition<Note>) -> ActionDefinition<Note> {
            definition
        }

        async fn authorize(_user: &(), note: &Note) -> laravel::Result<Access> {
            Ok(match note.title.as_str() {
                "theirs" => Access::deny("Not yours."),
                "anyone's" => Access::from(false),
                "gone" => Access::deny_as_not_found(),
                _ => Access::allow(),
            })
        }

        async fn handle(_note: &mut Note, _user: &(), _input: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }

    #[test]
    fn a_record_words_draws_and_badges_the_trigger_of_its_action() {
        let actions = Actions::<Notes>::new().add_with::<Pin>(|definition| {
            definition
                .label("Pin")
                .label_with(|note| if note.title == "pinned" { "Unpin" } else { "Pin" })
                .icon_with(|note| {
                    if note.title == "pinned" {
                        Icon::PinOff
                    } else {
                        Icon::Pin
                    }
                })
                .color_with(|note| {
                    if note.title == "pinned" {
                        Color::Gray
                    } else {
                        Color::Primary
                    }
                })
                .badge_with(|note| (note.title == "pinned").then(|| crate::Badge::new(1)))
        });
        let states = |title: &str| serde_json::to_value(ready(actions.states(&(), &note(title))).unwrap()).unwrap();
        assert_eq!(
            states("pinned"),
            json!({ "pin": { "label": "Unpin", "icon": "pin-off", "color": "gray", "badge": { "label": "1" } } })
        );
        assert_eq!(
            states("mine"),
            json!({ "pin": { "label": "Pin", "icon": "pin", "color": "primary" } })
        );
        assert_eq!(
            serde_json::to_value(actions.to_schema()).unwrap()[0]["label"],
            json!("Pin")
        );
    }

    #[test]
    fn a_denial_shows_as_a_toast_or_a_tooltip_with_its_own_message_or_the_fallback() {
        let notified = Actions::<Notes>::new().add_with::<Pin>(ActionDefinition::authorization_notification);
        let states = |actions: &Actions<Notes>, title: &str| {
            serde_json::to_value(ready(actions.states(&(), &note(title))).unwrap()).unwrap()
        };
        assert_eq!(
            states(&notified, "theirs"),
            json!({ "pin": { "authorizationNotification": "Not yours." } })
        );
        assert_eq!(states(&notified, "anyone's"), json!({}));
        assert_eq!(states(&notified, "gone"), json!({}));
        assert_eq!(states(&notified, "mine"), json!({ "pin": {} }));
        let denial = ready(notified.find("pin").unwrap().authorize(&(), &note("theirs"))).unwrap_err();
        assert_eq!(denial.status().as_u16(), 403);

        let fallback = Actions::<Notes>::new().add_with::<Pin>(|definition| {
            definition
                .authorization_tooltip()
                .authorization_message("Ask an editor.")
        });
        assert_eq!(
            states(&fallback, "anyone's"),
            json!({ "pin": { "disabled": true, "tooltip": "Ask an editor." } })
        );
        assert_eq!(
            states(&fallback, "theirs"),
            json!({ "pin": { "disabled": true, "tooltip": "Not yours." } })
        );
        let hidden = Actions::<Notes>::new().add_with::<Pin>(ActionDefinition::authorization_tooltip);
        assert_eq!(states(&hidden, "anyone's"), json!({}));
    }

    #[test]
    fn a_group_holds_sections_of_its_own() {
        let actions = Actions::<Notes>::new().group(
            ActionGroup::new()
                .add::<Publish>()
                .group(ActionGroup::new().label("Danger zone").add::<Archive>())
                .dropdown_placement(schema::DropdownPlacement::TopEnd)
                .dropdown_width(crate::Width::Small)
                .max_height(240),
        );
        let schema = serde_json::to_value(actions.to_schema()).unwrap();
        assert_eq!(schema[0]["group"][0]["name"], json!("publish"));
        assert_eq!(schema[0]["group"][1]["label"], json!("Danger zone"));
        assert_eq!(schema[0]["group"][1]["group"][0]["name"], json!("archive"));
        assert_eq!(schema[0]["dropdownPlacement"], json!("top-end"));
        assert_eq!(schema[0]["dropdownWidth"], json!("sm"));
        assert_eq!(schema[0]["maxHeight"], json!(240));
        assert!(actions.find("archive").is_ok());
        let states = serde_json::to_value(ready(actions.states(&(), &note("mine"))).unwrap()).unwrap();
        assert!(states.get("archive").is_some() && states.get("publish").is_some());
        let shown = serde_json::to_value(ready(actions.to_schema_for(&())).unwrap()).unwrap();
        assert_eq!(shown[0]["group"][1]["group"][0]["name"], json!("archive"));
    }

    #[test]
    #[should_panic(expected = "the action `archive` is added twice")]
    fn a_section_does_not_repeat_its_group() {
        let _ = ActionGroup::<Notes>::new()
            .add::<Archive>()
            .group(ActionGroup::new().add::<Archive>());
    }

    #[test]
    fn a_button_group_shows_its_actions_in_a_row() {
        let schema = serde_json::to_value(
            Actions::<Notes>::new()
                .group(ActionGroup::new().button_group().add::<Publish>())
                .to_schema(),
        )
        .unwrap();
        assert_eq!(schema[0]["buttonGroup"], json!(true));
    }
}
