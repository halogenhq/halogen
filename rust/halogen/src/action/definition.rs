use std::any::{Any, type_name};
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;
use std::time::Duration;

use laravel::auth::Access;
use laravel::rate_limit::Limit;
use laravel::routing::RouteModel;
use laravel::str::Str;
use laravel::time::ExactDuration;
use serde::Serialize;
use serde_json::{Map, Value};

use super::builtin::{IntoAttributes, IntoRelations, Replica};
use super::bulk::Titles;
use super::modal::{Modal, RecordModal};
use super::result::Answers;
use super::trigger::{Trigger, trigger_methods, trigger_style_methods};
use super::{Footer, FooterAction, Input, InputField};
use crate::form::{Form, FormComponent, FormData, FormSpec, IntoComponents, Step, Wizard};
use crate::i18n::Label;
use crate::resource::{BoxFuture, ErasedRecord, RecordFn};
use crate::schema::{self, KeyBinding};
use crate::{Badge, Color, Icon, ModelColumn, Notification};

pub(super) type FillFn<U> = dyn Fn(&ErasedRecord<'_>, &U) -> laravel::Result<Value> + Send + Sync;

pub(super) type UserBadgeFn<U> = dyn Fn(&U) -> BoxFuture<'static, Option<Badge>> + Send + Sync;

// What a closure typed by its user becomes. A definition is typed by its model alone, so it keeps the closure until the
// panel, which knows its user, boots and takes it.
pub(super) struct ForUser {
    user_type: &'static str,
    value: Box<dyn Any + Send + Sync>,
}

impl ForUser {
    pub(super) fn new<U: 'static, T: Any + Send + Sync>(value: T) -> Self {
        Self {
            user_type: type_name::<U>(),
            value: Box::new(value),
        }
    }

    // `mismatch` words the panic from the closure's user and the panel's.
    #[track_caller]
    pub(super) fn take<U: 'static, T: Any>(self, mismatch: impl FnOnce(&str, &str) -> String) -> T {
        match self.value.downcast() {
            Ok(value) => *value,
            Err(_) => panic!("{}", mismatch(self.user_type, type_name::<U>())),
        }
    }
}

/// The values that a record's row shows at once as an [`optimistic`](ActionDefinition::optimistic) or
/// [`optimistic_with`](ActionDefinition::optimistic_with) action runs on it, by column, before the
/// server answers: what the action writes, as `RowPatch::new().set(Comment::status, CommentStatus::Approved)`.
/// Each value is the column's Rust type, which the row holds as the record's JSON does.
pub struct RowPatch<M> {
    values: Map<String, Value>,
    model: PhantomData<fn(&M)>,
}

impl<M> std::fmt::Debug for RowPatch<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("RowPatch").finish_non_exhaustive()
    }
}

impl<M> RowPatch<M> {
    /// A patch that changes nothing yet.
    pub fn new() -> Self {
        Self {
            values: Map::new(),
            model: PhantomData,
        }
    }

    /// Shows `value` in `column`.
    ///
    /// # Panics
    ///
    /// When `value` doesn't serialize to JSON, as a map with keys other than strings doesn't.
    #[track_caller]
    pub fn set<C>(mut self, column: C, value: impl Into<C::Value>) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Serialize,
    {
        let value = match serde_json::to_value(value.into()) {
            Ok(value) => value,
            Err(error) => panic!("the row patch's `{}` isn't JSON: {error}", column.name()),
        };
        self.values.insert(column.name().to_owned(), value);
        self
    }
}

impl<M> Default for RowPatch<M> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Default)]
pub(super) struct PerRecord {
    label: Option<RecordFn<Label>>,
    icon: Option<RecordFn<Icon>>,
    color: Option<RecordFn<Color>>,
    tooltip: Option<RecordFn<Option<Label>>>,
    badge: Option<RecordFn<Option<Badge>>>,
    optimistic: Option<RecordFn<Map<String, Value>>>,
}

impl PerRecord {
    fn is_set(&self) -> bool {
        self.label.is_some()
            || self.icon.is_some()
            || self.color.is_some()
            || self.tooltip.is_some()
            || self.badge.is_some()
            || self.optimistic.is_some()
    }

    pub(super) fn apply(&self, record: &ErasedRecord<'_>, state: &mut schema::RecordActionState) {
        state.label = self.label.as_ref().map(|label| label.call(record).text());
        state.icon = self.icon.as_ref().map(|icon| icon.call(record));
        state.color = self.color.as_ref().map(|color| color.call(record));
        // A denial's message tells why the trigger is off.
        if state.tooltip.is_none() {
            state.tooltip = self
                .tooltip
                .as_ref()
                .and_then(|tooltip| tooltip.call(record))
                .map(|tooltip| tooltip.text());
        }
        state.badge = self
            .badge
            .as_ref()
            .and_then(|badge| badge.call(record))
            .map(Badge::into_schema);
        state.optimistic = self.optimistic.as_ref().map(|patch| patch.call(record));
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Denied {
    #[default]
    Hidden,
    Tooltip,
    Notification,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Authorization {
    pub(super) denied: Denied,
    pub(super) message: Option<Label>,
}

impl Authorization {
    pub(super) fn message(&self, access: Access) -> Option<String> {
        if self.denied == Denied::Hidden {
            return None;
        }
        let own = (access != Access::from(false))
            .then(|| access.authorize().err())
            .flatten()
            .filter(|denial| denial.status().as_u16() == 403)
            .map(|denial| denial.to_string());
        own.or_else(|| self.message.as_ref().map(Label::text))
    }
}

#[derive(Clone)]
pub(crate) struct RateLimit {
    pub(super) limit: Limit,
    pub(super) notification: Option<Arc<dyn Fn(ExactDuration) -> Notification + Send + Sync>>,
}

pub(super) struct FooterEntry {
    pub(super) name: &'static str,
    pub(super) footer: ForUser,
}

/// How an action shows, and on which records of the model `M`. `I` is the action's input, whose
/// fields [`schema`](Self::schema) lays out in the action's modal.
///
/// ```ignore
/// definition
///     .label("Publish")
///     .icon(Icon::Send)
///     .requires_confirmation()
///     .modal_description("Readers see the post at once.")
///     .visible_with(|post: &Post| !post.published)
/// ```
pub struct ActionDefinition<M, I = ()> {
    pub(super) spec: ActionSpec,
    types: PhantomData<fn(&M) -> I>,
}

#[derive(Default)]
pub(super) struct ActionSpec {
    trigger: Trigger,
    past_label: Option<Label>,
    pub(super) per_record: PerRecord,
    requires_confirmation: bool,
    requires_password_confirmation: bool,
    pub(super) destructive: bool,
    pub(super) modal: Modal,
    pub(super) record_modal: RecordModal,
    pub(super) form: Option<FormSpec>,
    has_steps: bool,
    pub(super) fill: Option<ForUser>,
    pub(super) footers: Vec<FooterEntry>,
    pub(super) visible: Option<RecordFn<bool>>,
    pub(super) disabled: Option<RecordFn<bool>>,
    pub(super) authorization: Authorization,
    deselect_records_after_completion: bool,
    pub(super) selected_records: Option<&'static str>,
    pub(super) in_modal: bool,
    pub(super) rate_limit: Option<RateLimit>,
    pub(super) count_badge: Option<ForUser>,
    pub(super) url: Option<RecordFn<Option<String>>>,
    pub(super) key_bindings: Vec<KeyBinding>,
    pub(super) downloads: bool,
    pub(super) openable: bool,
    pub(super) reveals: bool,
    pub(super) atomic: bool,
    pub(super) without_database_transactions: bool,
    pub(super) titles: Titles,
    pub(super) replica: Replica,
    pub(super) requires_version: bool,
    pub(super) optimistic: Option<Map<String, Value>>,
    pub(super) undoable: bool,
    pub(super) queued: bool,
    pub(super) run: super::queued::RunOptions,
    pub(super) write: Option<ForUser>,
}

impl<M, I> std::fmt::Debug for ActionDefinition<M, I> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.spec.fmt(formatter)
    }
}

impl std::fmt::Debug for ActionSpec {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ActionDefinition")
            .field("requires_confirmation", &self.requires_confirmation)
            .field("requires_password_confirmation", &self.requires_password_confirmation)
            .field("destructive", &self.destructive)
            .field("has_steps", &self.has_steps)
            .field(
                "deselect_records_after_completion",
                &self.deselect_records_after_completion,
            )
            .field("selected_records", &self.selected_records)
            .field("in_modal", &self.in_modal)
            .field("downloads", &self.downloads)
            .field("openable", &self.openable)
            .field("reveals", &self.reveals)
            .field("atomic", &self.atomic)
            .field("without_database_transactions", &self.without_database_transactions)
            .field("requires_version", &self.requires_version)
            .field("optimistic", &self.optimistic)
            .field("undoable", &self.undoable)
            .field("queued", &self.queued)
            .finish_non_exhaustive()
    }
}

impl<M: 'static, I: 'static> ActionDefinition<M, I> {
    pub(super) fn new() -> Self {
        Self {
            spec: ActionSpec::default(),
            types: PhantomData,
        }
    }

    trigger_methods!(spec.trigger);

    trigger_style_methods!(spec.trigger);

    /// What the activity log says of a run, as "Approved" for an action labelled "Approve". Without it, the log says
    /// "Ran Approve", or what the panel's translations give `activity.event.approve`.
    pub fn past_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.past_label = Some(label.into());
        self
    }

    /// The trigger's label on each record, in place of [`label`](Self::label), as one action that
    /// features a post or unfeatures it reads "Feature" or "Unfeature". The modal's heading follows
    /// it unless the modal sets its own. Only a record action has a record to read it from.
    pub fn label_with<L: Into<Label>>(mut self, label: impl Fn(&M) -> L + Send + Sync + 'static) -> Self {
        self.spec.per_record.label = Some(RecordFn::new(move |record: &M| label(record).into()));
        self
    }

    /// The trigger's icon on each record, in place of [`icon`](Self::icon). Only a record action has a
    /// record to read it from.
    pub fn icon_with(mut self, icon: impl Fn(&M) -> Icon + Send + Sync + 'static) -> Self {
        self.spec.per_record.icon = Some(RecordFn::new(icon));
        self
    }

    /// The trigger's color on each record, in place of [`color`](Self::color). Only a record action
    /// has a record to read it from.
    pub fn color_with(mut self, color: impl Fn(&M) -> Color + Send + Sync + 'static) -> Self {
        self.spec.per_record.color = Some(RecordFn::new(color));
        self
    }

    /// The trigger's tooltip on each record, in place of [`tooltip`](Self::tooltip), which shows for
    /// `None`, such as why a record disables the action:
    ///
    /// ```ignore
    /// definition
    ///     .disabled_with(|post: &Post| post.archived)
    ///     .tooltip_with(|post: &Post| post.archived.then_some("An archived post stays as it is."))
    /// ```
    ///
    /// The message of a denial that [`authorization_tooltip`](Self::authorization_tooltip) shows comes
    /// first. Only a record action has a record to read it from.
    pub fn tooltip_with<L: Into<Label>>(mut self, tooltip: impl Fn(&M) -> Option<L> + Send + Sync + 'static) -> Self {
        self.spec.per_record.tooltip = Some(RecordFn::new(move |record: &M| tooltip(record).map(Into::into)));
        self
    }

    /// The badge on the trigger's corner on each record, in place of
    /// [`count_badge`](Self::count_badge), or none. Only a record action has a record to read it
    /// from.
    pub fn badge_with(mut self, badge: impl Fn(&M) -> Option<Badge> + Send + Sync + 'static) -> Self {
        self.spec.per_record.badge = Some(RecordFn::new(badge));
        self
    }

    /// The badge on the trigger's corner for the page's user, in place of
    /// [`count_badge`](Self::count_badge), or none, such as the count of the records that wait for
    /// them. The page reads it after it shows, so a slow count doesn't hold it up:
    ///
    /// ```ignore
    /// definition.count_badge_with(|user: User| async move {
    ///     let pending = CommentResource::scoped_query(&user)?
    ///         .filter(Comment::status.eq(CommentStatus::Pending))
    ///         .count()
    ///         .await?;
    ///     Ok((pending > 0).then(|| Badge::new(pending).color(Color::Warning)))
    /// })
    /// ```
    ///
    /// Only a resource's or a page's action on no record reads one: a record action reads its badge
    /// per record with [`badge_with`](Self::badge_with). The panel fails to boot when `U` isn't the
    /// user of the action's resource or page.
    pub fn count_badge_with<U, F, Fut>(mut self, badge: F) -> Self
    where
        U: Clone + Send + Sync + 'static,
        F: Fn(U) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<Option<Badge>>> + Send + 'static,
    {
        let badge: Arc<UserBadgeFn<U>> = Arc::new(move |user| Box::pin(badge(user.clone())));
        self.spec.count_badge = Some(ForUser::new::<U, _>(badge));
        self
    }

    /// Asks the user to confirm before the action runs.
    pub fn requires_confirmation(mut self) -> Self {
        self.spec.requires_confirmation = true;
        self
    }

    /// Marks the action as one that destroys or unlinks what it runs on, as the built-in delete,
    /// force delete, detach and dissociate actions do, so that a client that runs it without the
    /// panel's pages, such as an MCP client, asks before it does. The panel's own trigger asks only
    /// when [`requires_confirmation`](Self::requires_confirmation) says so.
    pub fn destructive(mut self) -> Self {
        self.spec.destructive = true;
        self
    }

    /// Runs the action only for a user who confirmed it's them within the panel's
    /// [`password_confirmation`](crate::Panel::password_confirmation) timeout, three hours unless set,
    /// as Laravel's `password.confirm` middleware asks: their password, or their second factor when
    /// they turned one on. The page asks in a dialog before it sends the run. The server refuses a run
    /// without a recent confirmation, which runs nothing and leads to `{panel}/confirm-password`: that
    /// returns to the page once the user confirms, with a record action's modal open again on its
    /// record from the list. A request that expects JSON gets a `423` instead.
    pub fn requires_password_confirmation(mut self) -> Self {
        self.spec.requires_password_confirmation = true;
        self
    }

    /// Adds fields to the modal that collects the action's input before it runs, bound to the
    /// input's typed keys, as in `TextInput::new(PublishInput::note)`. Pass a tuple of up to 32 to
    /// mix field types. The input is validated by the fields' rules, as a create form's.
    ///
    /// A relationship select, such as `Select::relationship(ChangeAuthorInput::user_id, User::name)`,
    /// chooses among the records that the related model's resource offers the user, as the select's
    /// own [`query_with`](crate::form::Select::query_with) narrows them, whatever the resource's form
    /// has. The panel fails to boot without a resource of that model.
    ///
    /// # Panics
    ///
    /// When the modal is a wizard of [`steps`](Self::steps).
    #[track_caller]
    pub fn schema(mut self, components: impl IntoComponents<dyn FormComponent<I>>) -> Self {
        assert!(
            !self.spec.has_steps,
            "the action's modal has both `schema` and `steps`: put the fields of `schema` in a step"
        );
        let form = self.spec.form.get_or_insert_with(|| Form::<I>::new().into());
        form.add(components.into_components());
        self
    }

    /// Lays the modal's fields out in `steps`, a wizard that the user goes through one step at a
    /// time: "Next" opens the next step once the server finds the step's fields valid, over the
    /// Precognition protocol on the action's own endpoint, which runs nothing, and the last step
    /// runs the action. The modal keeps the open step to itself, out of the page's URL.
    ///
    /// ```ignore
    /// definition.steps([
    ///     Step::new("Event").schema([TextInput::new(ScheduleMeetupInput::title).required()]),
    ///     Step::new("Time").schema([DateTimePicker::new(ScheduleMeetupInput::starts_at).required()]),
    /// ])
    /// ```
    ///
    /// # Panics
    ///
    /// When the modal already has fields of [`schema`](Self::schema), or steps.
    #[track_caller]
    pub fn steps(mut self, steps: impl IntoIterator<Item = Step<dyn FormComponent<I>>>) -> Self {
        assert!(
            self.spec.form.is_none(),
            "the action's modal has both `schema` and `steps`: put the fields of `schema` in a step"
        );
        let wizard = steps.into_iter().fold(Wizard::new(), Wizard::step);
        self.spec.form = Some(Form::new().components((wizard,)).into());
        self.spec.has_steps = true;
        self
    }

    /// Opens the modal of a record action with the input that `fill_with` gives for the record and the
    /// user, such as the post's current author, in place of its fields' defaults. The page loads it
    /// when the modal opens, under the run's authorization, without the fields that the user may not
    /// see.
    ///
    /// ```ignore
    /// definition.fill_with(|post, _: &User| ChangeAuthorInput { user_id: post.user_id })
    /// ```
    ///
    /// The panel fails to boot when `U` isn't the resource's user, or when the action isn't a record
    /// action, since a bulk action has no one record to fill from.
    pub fn fill_with<U: 'static>(mut self, fill: impl Fn(&M, &U) -> I + Send + Sync + 'static) -> Self
    where
        I: Input,
    {
        let fill: Box<FillFn<U>> =
            Box::new(move |record, user| Ok(serde_json::to_value(fill(record.downcast_ref()?, user))?));
        self.spec.fill = Some(ForUser::new::<U, _>(fill));
        self
    }

    /// Offers the action `A` beside the modal's submit button, such as "Schedule instead" in
    /// Publish's modal. It validates this modal's input first, as a run would, then opens `A`'s
    /// modal over this one, filled from that input by [`FooterAction::fill`]. When `A` runs, both
    /// modals close, since it ran instead; when its modal closes, this one is as the user left it,
    /// with the focus back on `A`'s button.
    ///
    /// `A` runs at its parent's endpoint, as `{action}.{footer}`, under its own `authorize`, and may
    /// offer footer actions of its own.
    ///
    /// # Panics
    ///
    /// When the modal offers an action of the same name already.
    #[track_caller]
    pub fn extra_footer_action<A>(mut self) -> Self
    where
        I: Input,
        A: FooterAction<I, Model = M>,
    {
        assert!(
            self.spec.footers.iter().all(|footer| footer.name != A::NAME),
            "the footer action `{}` is added twice: call `extra_footer_action` once for it",
            A::NAME,
        );
        self.spec.footers.push(FooterEntry {
            name: A::NAME,
            footer: ForUser::new::<A::User, _>(Footer::new::<A, I>()),
        });
        self
    }

    /// Shows the action only on the records for which `visible_with` is true. A request that runs it on
    /// another record is a `403`.
    pub fn visible_with(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.spec.visible = Some(RecordFn::new(visible));
        self
    }

    /// Disables the action on the records for which `disabled_with` is true. A request that runs it on
    /// one is a `403`.
    pub fn disabled_with(mut self, disabled: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.spec.disabled = Some(RecordFn::new(disabled));
        self
    }

    /// Shows the action disabled, with the message of `authorize`'s denial as its tooltip, on the
    /// records that the user may not run it on, instead of hiding it there. A denial without a
    /// message of its own, such as a policy's `false`, still hides it, unless
    /// [`authorization_message`](Self::authorization_message) gives one.
    pub fn authorization_tooltip(mut self) -> Self {
        self.spec.authorization.denied = Denied::Tooltip;
        self
    }

    /// Shows the action on the records that the user may not run it on, instead of hiding it there,
    /// and shows the message of `authorize`'s denial as a danger toast when the user clicks it,
    /// without running it. A denial without a message of its own still hides it, unless
    /// [`authorization_message`](Self::authorization_message) gives one.
    pub fn authorization_notification(mut self) -> Self {
        self.spec.authorization.denied = Denied::Notification;
        self
    }

    /// The message that [`authorization_tooltip`](Self::authorization_tooltip) and
    /// [`authorization_notification`](Self::authorization_notification) show for a denial that
    /// gives none of its own, such as a policy's `false`.
    pub fn authorization_message(mut self, message: impl Into<Label>) -> Self {
        self.spec.authorization.message = Some(message.into());
        self
    }

    /// Clears the table's selection once the bulk action has run, as a bulk delete does. The
    /// selection stays by default, so that another bulk action can run on the same records.
    pub fn deselect_records_after_completion(mut self) -> Self {
        self.spec.deselect_records_after_completion = true;
        self
    }

    /// Gives the record action the table's selected records, as "Copy category to selected" copies
    /// a post's category from its row to the posts the user selected: the input's `field` receives
    /// their route keys, typed by the model's route key. A row runs the action with the selected
    /// rows of the list, and the run keeps only the keys of records within the resource's query
    /// scope, at most the table's `max_selectable_records`; a page header has no selection, so the
    /// field is empty there. Selecting a record authorizes nothing: `handle` checks the policy on
    /// each record it writes. The table offers the selection without a bulk action once it is
    /// [`selectable`](crate::table::Table::selectable).
    ///
    /// ```ignore
    /// #[derive(Input, Serialize, Deserialize)]
    /// pub struct CopyCategoryInput {
    ///     pub posts: Vec<i64>,
    /// }
    ///
    /// definition.access_selected_records(CopyCategoryInput::posts)
    /// ```
    pub fn access_selected_records<K>(mut self, field: InputField<I, Vec<K>>) -> Self
    where
        M: RouteModel<Key = K>,
        K: 'static,
    {
        self.spec.selected_records = Some(ModelColumn::<I>::name(&field));
        self
    }

    /// Shows the record's View page in a modal over the current page instead of going to it, for the
    /// built-in `ViewAction`: `actions.add_with::<ViewAction>(|definition| definition.in_modal())`.
    pub fn in_modal(mut self) -> Self {
        self.spec.in_modal = true;
        self
    }

    /// Lets each user run the action as often as `limit` allows, such as `Limit::per_minute(5)` or
    /// `Limit::per_day(3)`, on each record for a record action, counted by the framework's rate
    /// limiter in the default cache store. A run over the limit is a `429`, with a toast that tells
    /// when to try again, and the action doesn't run.
    pub fn rate_limit(mut self, limit: Limit) -> Self {
        let notification = self
            .spec
            .rate_limit
            .take()
            .and_then(|rate_limit| rate_limit.notification);
        self.spec.rate_limit = Some(RateLimit { limit, notification });
        self
    }

    /// The toast of a run over the action's rate limit, in place of the panel's "Too many
    /// attempts", from how long the user waits before the next run, with the status it sets:
    ///
    /// ```ignore
    /// definition.rate_limit(Limit::per_day(3)).rate_limited_notification_with(|wait| {
    ///     Notification::new("Three test emails a day")
    ///         .body(format!("Send the next one in {} hours.", wait.as_secs().div_ceil(3600)))
    ///         .status(Status::Warning)
    /// })
    /// ```
    ///
    /// # Panics
    ///
    /// When the action has no rate limit to go over.
    #[track_caller]
    pub fn rate_limited_notification_with(
        mut self,
        notification: impl Fn(ExactDuration) -> Notification + Send + Sync + 'static,
    ) -> Self {
        let rate_limit = self.spec.rate_limit.as_mut().expect(
            "the action has no rate limit to go over: call `rate_limit` before `rate_limited_notification_with`",
        );
        rate_limit.notification = Some(Arc::new(notification));
        self
    }

    /// Lets the action's `handle` answer with a file, through
    /// [`ActionResult::download`](super::ActionResult::download), such as a statement that it writes
    /// as it streams. The run's request checks and validates the input as any run does, then sends
    /// the browser to a one-time link for the user, where the action runs and streams its file while
    /// the page stays as it is. A record action, a [`ResourceAction`](super::ResourceAction), a
    /// [`PageAction`](super::PageAction) and a [`BulkCollectionAction`](super::BulkCollectionAction)
    /// download.
    ///
    /// The panel keeps the file instead, and the action runs once, when the action is
    /// [`openable`](Self::openable), runs in a relation manager or is [`queued`](Self::queued), whose
    /// user's notification then offers the file. The file stays on the panel's
    /// [`files_disk`](crate::Panel::files_disk) for its
    /// [`exports_retention`](crate::Panel::exports_retention), and `halogen:prune` deletes it.
    pub fn downloads(mut self) -> Self {
        self.spec.downloads = true;
        self
    }

    /// Lets the action answer with a file, as [`downloads`](Self::downloads) does, which opens over
    /// the page: an image, a PDF, audio or video, which the server tells by the file's first bytes. Any
    /// other file downloads. The panel keeps the file, so that the user may read it and then download
    /// it.
    pub fn openable(mut self) -> Self {
        self.spec.downloads = true;
        self.spec.openable = true;
        self
    }

    /// Lets the action's `handle` answer with values that the page shows once, through
    /// [`ActionResult::reveal`](super::ActionResult::reveal), such as the key that it just made. A record
    /// action, a [`ResourceAction`](super::ResourceAction), a [`PageAction`](super::PageAction), a
    /// [`PanelAction`](super::PanelAction) in the user menu and a
    /// [`BulkCollectionAction`](super::BulkCollectionAction) reveal values.
    ///
    /// Only the panel's pages run it: the HTTP API, the MCP server and the assistant answer that it runs
    /// there, before it does anything. The panel fails to boot when the action is also
    /// [`queued`](Self::queued), whose page is gone by the time it ends, or [`downloads`](Self::downloads).
    pub fn reveals(mut self) -> Self {
        self.spec.reveals = true;
        self
    }

    /// Runs the bulk action on every selected record or on none: the records run in one
    /// transaction, and a record whose `handle` fails, with a [`Fail`](super::Fail) or any other
    /// error, rolls them all back. A [`Skip`](super::Skip) still skips its record alone.
    pub fn atomic(mut self) -> Self {
        self.spec.atomic = true;
        self
    }

    /// Runs the action outside the transaction that the panel's
    /// [`database_transactions`](crate::Panel::database_transactions) or the resource opens for it.
    /// An action that calls a service, such as a payment gateway or a search engine, takes it: a
    /// transaction would hold its connection and its locks for the length of the call, and couldn't
    /// take the call back. So does one whose work queries the database from a task or a thread of its
    /// own, which can't join the transaction. An error then rolls back nothing that `handle` wrote, so
    /// it opens a transaction of its own around the writes that belong together.
    ///
    /// A record is read and authorized again right before `handle`, as with a transaction, but stays
    /// unlocked while it runs. A page's, the user menu's, a record's and a bulk action take it. The
    /// panel fails to boot when an [`atomic`](Self::atomic) action does, a built-in one, whose write
    /// is the resource's, or one that runs in no transaction anyway: a resource's on no record, or a
    /// form's.
    pub fn without_database_transactions(mut self) -> Self {
        self.spec.without_database_transactions = true;
        self
    }

    /// Runs the action only on the record as the user saw it: a run carries the record's version as
    /// the page or the row showed it (D24), and the panel refuses a run on a record that changed
    /// since, before `handle`, so that nothing runs. A record action's run then shows "The post
    /// has changed. Reload and try again." as a danger toast, worded with the resource's model label. A
    /// bulk action takes each selected row's version from the list and rejects a record that changed
    /// since, as "changed since you selected it", while the others run; it runs on the rows the user
    /// chose, never on every matching record, which carries no versions. A run that names no version is
    /// refused.
    pub fn requires_version(mut self) -> Self {
        self.spec.requires_version = true;
        self
    }

    /// Offers to undo the run from its toast: an "Undo" under it puts back the values that the run
    /// changed in the form's fields of each record, as the run's
    /// [`ActionRan`](crate::events::ActionRan) or [`BulkActionRan`](crate::events::BulkActionRan)
    /// events report them, for the user who ran it, until the toast closes, within ten minutes. The undo is an update of
    /// those fields alone, under the policy's `update`, their rules and the record's version as the
    /// run left it, all in one transaction: a record that changed since keeps its values, and the
    /// undo's toast tells how many. A secret value, which the events mask, isn't put back. Only a
    /// resource's record and bulk actions offer it.
    pub fn undoable(mut self) -> Self {
        self.spec.undoable = true;
        self
    }

    /// Runs the action on the queue rather than during the request, and shows its progress until it
    /// finishes. The request validates the input, authorizes the run and counts it against the
    /// [`rate_limit`](Self::rate_limit), then answers at once. The run's jobs authorize each record
    /// again, with the input validated again, as the user may have lost access since.
    ///
    /// A record action, and an action on no record of a list's or a page's header, runs as one job,
    /// whose toast is the run's notification. A bulk action freezes the selected keys, up to
    /// [`MAX_QUEUED_RECORDS`](super::MAX_QUEUED_RECORDS), and runs them in chunks of 100 records, one
    /// job each. An [`atomic`](Self::atomic) one runs as one job that writes the whole selection in
    /// one transaction, and a bulk collection action as one job over every selected record that its
    /// user may run it on. The user can cancel the run while it goes, which skips the jobs that
    /// haven't started, and once it ends, a database notification sums up what it did, so the panel
    /// needs [`database_notifications`](crate::Panel::database_notifications), whose store's derive
    /// writes the jobs, and the boot refuses a queued action without them. The page reloads what it
    /// shows once a run that it followed ends. Each job runs once, for at most a minute unless
    /// [`timeout`](Self::timeout) says otherwise. An action that [`downloads`](Self::downloads) writes
    /// its file in the job, and the notification offers it. A queued action neither shows its outcome at
    /// once, nor offers an undo, nor takes a file in its modal, since a job has no session for the files
    /// that a modal uploads.
    pub fn queued(mut self) -> Self {
        self.spec.queued = true;
        self
    }

    /// Runs the action on the queue as [`queued`](Self::queued) does, on the queue `name`, such as
    /// `"backups"`, so that a worker of its own takes its runs, as
    /// `queue:work --queue=backups` does, and they wait for no other job.
    pub fn queue(mut self, name: &str) -> Self {
        self.spec.queued = true;
        self.spec.run.queue = Some(name.to_owned());
        self
    }

    /// How long each job of a [queued](Self::queued) run may take, such as `6.hours()` for a backup,
    /// rather than a minute. A job that takes longer stops, its records fail as out of time, and the
    /// run's notification says that it didn't finish.
    ///
    /// # Panics
    ///
    /// When `length` is shorter than a second or longer than a day, which a queued run is kept for.
    #[track_caller]
    pub fn timeout(mut self, length: impl Into<ExactDuration>) -> Self {
        let length = *length.into();
        assert!(
            (Duration::from_secs(1)..=super::queued::LIFETIME).contains(&length),
            "the timeout of {length:?} is shorter than a second or longer than a day, which a queued run is kept for",
        );
        self.spec.run.timeout = Some(length);
        self
    }

    /// Runs one [queued](Self::queued) run of the action at a time in each panel and tenant, as
    /// Laravel's `WithoutOverlapping` does: while one is queued or running, the action answers its
    /// user that it is running already, and runs nothing.
    pub fn without_overlapping(mut self) -> Self {
        self.spec.run.without_overlapping = true;
        self
    }

    /// The title of a bulk action's toast when it ran on every selected record, in place of the
    /// panel's count of them. The toast's body still counts what it skipped.
    pub fn success_notification_title(mut self, title: impl Into<Label>) -> Self {
        self.spec.titles.success = Some(title.into());
        self
    }

    /// The title of a bulk action's toast when it skipped or failed on some of the selected records,
    /// in place of the panel's count of them. The toast's body counts them by reason.
    pub fn failure_notification_title(mut self, title: impl Into<Label>) -> Self {
        self.spec.titles.failure = Some(title.into());
        self
    }

    /// Leaves `attributes` out of the copy that the built-in [`ReplicateAction`](super::ReplicateAction) makes: a
    /// column's value, which the form's defaults, or [`mutate_record_data_with`](Self::mutate_record_data_with), fill,
    /// the records that a `#[belongs_to_many]` field chooses, and a related value that copies itself, such as a media
    /// collection's files, which the copy goes without, as in
    /// `excluded_attributes([Attribute::relationship(Post::tags), Attribute::related_value("photos")])`.
    pub fn excluded_attributes(mut self, attributes: impl IntoAttributes<M>) -> Self {
        for attribute in attributes.into_attributes() {
            self.spec.replica.exclude(attribute);
        }
        self
    }

    /// Gives the copy that the built-in [`ReplicateAction`](super::ReplicateAction) makes the items of the create form's
    /// repeaters over `relations`, as in `copied_items(Invoice::lines)`, or a tuple of them: those of a
    /// [`Repeater::has_many`](crate::form::Repeater::has_many) as new records, with the items of the repeaters in them,
    /// and the links of a [`Repeater::belongs_to_many`](crate::form::Repeater::belongs_to_many) with their join rows'
    /// values.
    ///
    /// The items keep their order, and go through the rules, the hooks and the related resource's policy as those of a
    /// new record do. A policy whose `create` refuses the user leaves the repeater's items behind, and the toast names
    /// them.
    pub fn copied_items<By>(mut self, relations: impl IntoRelations<M, By>) -> Self {
        self.spec.replica.copy_items(relations.into_relations());
        self
    }

    /// Changes the values that the built-in [`ReplicateAction`](super::ReplicateAction) copies from
    /// `record` before the copy is created through the form, as next month's meetup moves the dates
    /// of this one:
    ///
    /// ```ignore
    /// definition.mutate_record_data_with(|data, meetup: &Meetup| {
    ///     data.insert(Meetup::starts_at, meetup.starts_at.add_months(1));
    /// })
    /// ```
    ///
    /// The items that [`copied_items`](Self::copied_items) takes are [`FormData::items`] and
    /// [`FormData::insert_items`].
    pub fn mutate_record_data_with(mut self, mutate: impl Fn(&mut FormData<M>, &M) + Send + Sync + 'static) -> Self {
        self.spec.replica.mutate = Some(Box::new(move |values, record| {
            let mut data = FormData::from_values(values);
            mutate(&mut data, record.typed());
            data.into_values()
        }));
        self
    }

    // A request that runs the action anyway still runs its `handle`.
    pub(super) fn url_with(mut self, url: impl Fn(&M) -> Option<String> + Send + Sync + 'static) -> Self {
        self.spec.url = Some(RecordFn::new(url));
        self
    }
}

impl ActionSpec {
    #[track_caller]
    pub(super) fn to_schema(&self, name: &str) -> schema::Action {
        assert!(
            self.fill.is_none()
                && !self.record_modal.is_set()
                && self.footers.is_empty()
                && !self.per_record.is_set()
                && self.selected_records.is_none(),
            "the action `{name}` has no one record for `fill_with`, `content`, `modal_heading_with`, \
             `modal_description_with`, `extra_footer_action`, `label_with`, `icon_with`, `color_with`, \
             `tooltip_with`, `badge_with`, `optimistic_with` or `access_selected_records`: only a record action has one",
        );
        assert!(
            self.count_badge.is_none(),
            "the action `{name}` reads its badge per request with `count_badge_with`, which only a resource's or a \
             page's action on no record does: a record action reads one per record with `badge_with`",
        );
        assert!(
            !(self.atomic && self.without_database_transactions),
            "the action `{name}` is `atomic`, so it runs in a transaction: remove its `without_database_transactions`",
        );
        assert!(
            !(self.reveals && (self.queued || self.downloads)),
            "the action `{name}` reveals values, which only the page that ran it shows: remove its `reveals`, or its \
             `queued`, `downloads` and `openable`",
        );
        let mut action = schema::Action {
            name: name.to_owned(),
            requires_confirmation: self.requires_confirmation,
            requires_password_confirmation: self.requires_password_confirmation,
            schema: self.form.as_ref().map(|form| form.to_schema().components),
            deselect_records_after_completion: self.deselect_records_after_completion,
            in_modal: self.in_modal,
            key_bindings: self.key_bindings.clone(),
            requires_version: self.requires_version,
            optimistic: self.optimistic.clone(),
            queued: self.queued,
            downloads: self.downloads,
            openable: self.openable,
            past_label: self.past_label.as_ref().map(Label::text),
            ..schema::Action::default()
        };
        let label = self
            .trigger
            .label
            .as_ref()
            .map_or_else(|| default_label(name), Label::text);
        self.trigger.apply(&mut action, label);
        self.modal.apply(&mut action);
        action.modal_width = action.modal_width.or_else(|| action.default_modal_width());
        action
    }

    pub(super) fn words(&self) -> Words {
        Words {
            past_label: self.past_label.clone(),
            modal_heading: self.modal.heading.clone(),
            modal_description: self.modal.description.clone(),
            modal_submit_action_label: self.modal.submit_action_label.clone(),
            ..self.trigger.words()
        }
    }

    #[track_caller]
    pub(super) fn assert_no_transaction_to_leave(&self, name: &str) {
        assert!(
            !self.without_database_transactions,
            "the action `{name}` runs in no transaction already: remove its `without_database_transactions`",
        );
    }

    pub(super) fn answers(&self) -> Answers {
        Answers {
            downloads: self.downloads,
            openable: self.openable,
            reveals: self.reveals,
        }
    }

    // The export and the import run from dialogs of their own, whose endpoints read none of these.
    #[track_caller]
    pub(super) fn assert_words_alone(&self, name: &str) {
        assert!(
            self.form.is_none()
                && self.footers.is_empty()
                && self.rate_limit.is_none()
                && !self.requires_password_confirmation
                && !self.queued
                && !self.without_database_transactions,
            "the built-in action `{name}` runs from a dialog of its own: remove its `schema`, `steps`, \
             `extra_footer_action`, `rate_limit`, `requires_password_confirmation`, `queued` and \
             `without_database_transactions`, which that dialog doesn't use",
        );
    }

    pub(super) fn is_optimistic(&self) -> bool {
        self.optimistic.is_some() || self.per_record.optimistic.is_some()
    }
}

impl<M: 'static> ActionDefinition<M, ()> {
    /// Shows the run's outcome at once, before the server answers, in the row of each record that it
    /// runs on: `patch`'s values, the same on every record, which is what the action writes, such as
    /// an approved comment's status. A record action's row and every selected row of a bulk action
    /// show it, and a modal closes as the run starts. A run that the server refuses, such as for the
    /// policy or for a record that changed since the row showed it, puts the rows back and shows the
    /// refusal's toast; a run that goes through shows each record as saved, so a record that the bulk
    /// action skipped shows its own values again.
    ///
    /// ```ignore
    /// definition.optimistic(RowPatch::new().set(Comment::status, CommentStatus::Approved))
    /// ```
    ///
    /// The patch doesn't read the record, so it holds whatever another user changed since, and the
    /// run carries no version unless [`requires_version`](Self::requires_version) asks for one. An
    /// action with input has fields whose errors keep its modal open, so only an action without input
    /// shows its outcome at once.
    pub fn optimistic(mut self, patch: RowPatch<M>) -> Self {
        self.spec.optimistic = Some(patch.values);
        self.spec.per_record.optimistic = None;
        self
    }

    /// Shows the run's outcome in the record's row at once, before the server answers, as `patch`
    /// gives it from the record as its row showed it, such as a flag that the action turns over. A
    /// modal closes as the run starts. A run that the server refuses puts the row back and shows the
    /// refusal's toast; a run that goes through shows the record as saved.
    ///
    /// ```ignore
    /// definition.optimistic_with(|post| RowPatch::new().set(Post::featured, !post.featured))
    /// ```
    ///
    /// The run carries the row's version, as [`requires_version`](Self::requires_version) has it,
    /// so a patch never stands for a record that someone else changed. Only a record action without
    /// input has one row to read it from; a patch that is the same on every record is
    /// [`optimistic`](Self::optimistic)'s.
    pub fn optimistic_with(mut self, patch: impl Fn(&M) -> RowPatch<M> + Send + Sync + 'static) -> Self {
        self.spec.per_record.optimistic = Some(RecordFn::new(move |record: &M| patch(record).values));
        self.spec.optimistic = None;
        self.spec.requires_version = true;
        self
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Words {
    pub(crate) label: Option<Label>,
    pub(crate) tooltip: Option<Label>,
    pub(crate) past_label: Option<Label>,
    pub(crate) modal_heading: Option<Label>,
    pub(crate) modal_description: Option<Label>,
    pub(crate) modal_submit_action_label: Option<Label>,
}

pub(super) fn localized(mut schema: schema::Action, words: &Words) -> schema::Action {
    let text = |label: &Option<Label>| label.as_ref().map(Label::text);
    if let Some(label) = &words.label {
        schema.label = label.text();
    }
    if words.tooltip.is_some() {
        schema.tooltip = text(&words.tooltip);
    }
    if words.past_label.is_some() {
        schema.past_label = text(&words.past_label);
    }
    if words.modal_heading.is_some() {
        schema.modal_heading = text(&words.modal_heading);
    }
    if words.modal_description.is_some() {
        schema.modal_description = text(&words.modal_description);
    }
    if words.modal_submit_action_label.is_some() {
        schema.modal_submit_action_label = text(&words.modal_submit_action_label);
    }
    schema
}

// A built-in's is the panel's own English, which its name isn't always.
pub(super) fn default_label(name: &str) -> String {
    match name {
        "attach" | "associate" => "Add existing".to_owned(),
        "detach" | "dissociate" => "Remove".to_owned(),
        "force-delete" => "Delete permanently".to_owned(),
        "replicate" => "Duplicate".to_owned(),
        _ => in_words(name),
    }
}

/// The words of a kebab-case name, as "Send to press" for `send-to-press`.
pub(crate) fn in_words(name: &str) -> String {
    name.replace('-', " ").upper_first()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::i18n::tests::localized as application;
    use crate::{Color, Icon};

    #[test]
    fn the_label_defaults_to_the_name_as_a_sentence() {
        assert_eq!(default_label("publish"), "Publish");
        assert_eq!(default_label("publish-selected"), "Publish selected");
        assert_eq!(default_label(""), "");
    }

    #[test]
    fn an_action_carries_its_label_icon_color_and_confirmation() {
        let definition = ActionDefinition::<(), ()>::new()
            .label("Send it")
            .icon(Icon::Send)
            .color(Color::Success)
            .requires_confirmation();
        assert_eq!(
            serde_json::to_value(definition.spec.to_schema("publish")).unwrap(),
            json!({
                "name": "publish",
                "label": "Send it",
                "icon": "send",
                "color": "success",
                "requiresConfirmation": true,
                "modalWidth": "md",
            })
        );
    }

    #[test]
    fn an_action_shows_as_a_button_a_link_or_an_icon() {
        let view =
            |definition: ActionDefinition<()>| serde_json::to_value(definition.spec.to_schema("publish")).unwrap();
        assert_eq!(view(ActionDefinition::new().button())["view"], json!("button"));
        assert_eq!(view(ActionDefinition::new().link())["view"], json!("link"));
        let icon = view(
            ActionDefinition::new()
                .icon(Icon::Send)
                .icon_button()
                .tooltip("Publish now"),
        );
        assert_eq!(icon["view"], json!("iconButton"));
        assert_eq!(icon["label"], json!("Publish"));
        assert_eq!(icon["tooltip"], json!("Publish now"));
    }

    #[test]
    fn a_trigger_shows_as_a_badge_outlined_sized_and_labeled_from_a_size() {
        use crate::schema::{ActionSize, ContainerSize, IconPosition};

        let schema =
            |definition: ActionDefinition<()>| serde_json::to_value(definition.spec.to_schema("pending")).unwrap();
        let badge = schema(
            ActionDefinition::new()
                .badge()
                .color(Color::Warning)
                .count_badge(Badge::new(12).color(Color::Warning)),
        );
        assert_eq!(badge["view"], json!("badge"));
        assert_eq!(badge["badge"], json!({ "label": "12", "color": "warning" }));
        let button = schema(
            ActionDefinition::new()
                .icon(Icon::Send)
                .outlined()
                .size(ActionSize::Large)
                .icon_position(IconPosition::After)
                .labeled_from(ContainerSize::Md),
        );
        assert_eq!(button["outlined"], json!(true));
        assert_eq!(button["size"], json!("lg"));
        assert_eq!(button["iconPosition"], json!("after"));
        assert_eq!(button["labeledFrom"], json!("md"));
    }

    #[test]
    #[should_panic(expected = "only a record action has one")]
    fn only_a_record_action_words_its_trigger_per_record() {
        let _ = ActionDefinition::<(), ()>::new()
            .label_with(|()| "Pin")
            .spec
            .to_schema("pin");
    }

    #[test]
    fn a_record_gives_its_trigger_a_tooltip_unless_a_denial_has_one() {
        let definition = ActionDefinition::<(), ()>::new().tooltip_with(|()| Some("Archived posts stay."));
        let mut state = schema::RecordActionState::default();
        definition.spec.per_record.apply(&ErasedRecord::none(), &mut state);
        assert_eq!(state.tooltip.as_deref(), Some("Archived posts stay."));
        let mut denied = schema::RecordActionState {
            tooltip: Some("Only editors archive posts.".to_owned()),
            ..schema::RecordActionState::default()
        };
        definition.spec.per_record.apply(&ErasedRecord::none(), &mut denied);
        assert_eq!(denied.tooltip.as_deref(), Some("Only editors archive posts."));
    }

    struct Status;

    impl ModelColumn<()> for Status {
        type Value = String;

        fn name(&self) -> &'static str {
            "status"
        }
    }

    #[test]
    fn an_optimistic_action_patches_its_row_and_carries_the_version() {
        let definition =
            ActionDefinition::<(), ()>::new().optimistic_with(|()| RowPatch::new().set(Status, "approved"));
        assert!(definition.spec.requires_version);
        let mut state = schema::RecordActionState::default();
        definition.spec.per_record.apply(&ErasedRecord::none(), &mut state);
        assert_eq!(
            state.optimistic.map(Value::Object),
            Some(json!({ "status": "approved" }))
        );
    }

    #[test]
    #[should_panic(expected = "only a record action has one")]
    fn only_a_record_action_shows_its_outcome_at_once() {
        let _ = ActionDefinition::<(), ()>::new()
            .optimistic_with(|()| RowPatch::new().set(Status, "spam"))
            .spec
            .to_schema("mark-as-spam");
    }

    #[test]
    fn a_fixed_patch_shows_on_every_row_without_a_version() {
        let schema = ActionDefinition::<(), ()>::new()
            .label("Approve")
            .optimistic(RowPatch::new().set(Status, "approved"))
            .spec
            .to_schema("approve-selected");
        assert_eq!(
            schema.optimistic.map(Value::Object),
            Some(json!({ "status": "approved" })),
            "a bulk action's schema carries the patch, since no row's state does"
        );
        assert!(!schema.requires_version);
        let required = ActionDefinition::<(), ()>::new()
            .optimistic(RowPatch::new().set(Status, "approved"))
            .requires_version()
            .spec
            .to_schema("approve");
        assert!(required.requires_version);
    }

    #[test]
    fn a_fixed_patch_and_a_patch_per_record_replace_each_other() {
        let fixed = ActionDefinition::<(), ()>::new()
            .optimistic_with(|()| RowPatch::new().set(Status, "spam"))
            .optimistic(RowPatch::new().set(Status, "approved"));
        assert!(fixed.spec.per_record.optimistic.is_none());
        assert!(fixed.spec.is_optimistic());
        let per_record = ActionDefinition::<(), ()>::new()
            .optimistic(RowPatch::new().set(Status, "approved"))
            .optimistic_with(|()| RowPatch::new().set(Status, "spam"));
        assert!(per_record.spec.optimistic.is_none());
        assert!(per_record.spec.is_optimistic());
    }

    #[test]
    #[should_panic(expected = "show its outcome at once")]
    fn a_queued_action_shows_no_fixed_patch() {
        let definition = ActionDefinition::<(), ()>::new()
            .optimistic(RowPatch::new().set(Status, "approved"))
            .queued();
        super::super::queued::assert_queueable("approve-selected", &definition.spec);
    }

    #[test]
    #[should_panic(expected = "the action `rotate-key` reveals values, which only the page that ran it shows")]
    fn a_queued_action_reveals_no_value() {
        let _ = ActionDefinition::<(), ()>::new()
            .reveals()
            .queued()
            .spec
            .to_schema("rotate-key");
    }

    #[test]
    #[should_panic(expected = "the action `rotate-key` reveals values, which only the page that ran it shows")]
    fn an_action_answers_with_a_file_or_with_values() {
        let _ = ActionDefinition::<(), ()>::new()
            .openable()
            .reveals()
            .spec
            .to_schema("rotate-key");
    }

    #[test]
    #[should_panic(expected = "no row to show its outcome in at once")]
    fn an_action_on_no_record_shows_no_patch() {
        let _ = super::super::RecordLessAction::<()>::defined(
            "sync-partner-feed",
            "SyncPartnerFeed",
            ActionDefinition::<(), ()>::new()
                .optimistic(RowPatch::new().set(Status, "synced"))
                .spec,
        );
    }

    #[test]
    fn a_rate_limit_takes_any_limit_and_keeps_its_toast() {
        let toast = |_| Notification::new("Three a day");
        let definition = ActionDefinition::<(), ()>::new()
            .rate_limit(Limit::per_minute(5))
            .rate_limited_notification_with(toast)
            .rate_limit(Limit::per_day(3));
        let rate_limit = definition.spec.rate_limit.unwrap();
        assert_eq!(rate_limit.limit, Limit::per_day(3));
        let wait = ExactDuration::from(std::time::Duration::from_secs(60));
        assert_eq!(
            rate_limit.notification.map(|toast| toast(wait)),
            Some(Notification::new("Three a day"))
        );
    }

    #[test]
    #[should_panic(expected = "the action has no rate limit to go over: call `rate_limit` before")]
    fn a_rate_limited_toast_needs_a_rate_limit() {
        let _ = ActionDefinition::<(), ()>::new().rate_limited_notification_with(|_| Notification::new("Slow down"));
    }

    #[test]
    fn a_denial_without_words_of_its_own_takes_the_fallback() {
        let shown = |authorization: &Authorization, access: Access| authorization.message(access);
        let hidden = Authorization::default();
        assert_eq!(shown(&hidden, Access::deny("Not yours.")), None);
        let tooltip = Authorization {
            denied: Denied::Tooltip,
            message: None,
        };
        assert_eq!(shown(&tooltip, Access::deny("Not yours.")), Some("Not yours.".into()));
        assert_eq!(shown(&tooltip, Access::from(false)), None);
        let fallback = Authorization {
            denied: Denied::Notification,
            message: Some("Ask an editor.".into()),
        };
        assert_eq!(shown(&fallback, Access::from(false)), Some("Ask an editor.".into()));
        assert_eq!(
            shown(&fallback, Access::deny_as_not_found()),
            Some("Ask an editor.".into())
        );
        assert_eq!(shown(&fallback, Access::deny("Not yours.")), Some("Not yours.".into()));
    }

    #[laravel::test(app = application)]
    fn an_actions_words_follow_the_requests_locale(_app: laravel::Application) {
        let definition = ActionDefinition::<(), ()>::new()
            .label("Calendar")
            .tooltip("Calendar")
            .modal_heading("Calendar")
            .modal_description("Plan the week.")
            .modal_submit_action_label("Calendar");
        let schema = definition.spec.to_schema("open-calendar");
        assert_eq!(schema.modal_heading.as_deref(), Some("Calendar"));
        crate::i18n::set_locale("vi");
        let localized = localized(schema, &definition.spec.words());
        assert_eq!(
            (
                localized.label.as_str(),
                localized.tooltip.as_deref(),
                localized.modal_heading.as_deref(),
                localized.modal_description.as_deref(),
                localized.modal_submit_action_label.as_deref(),
            ),
            ("Lịch", Some("Lịch"), Some("Lịch"), Some("Plan the week."), Some("Lịch"))
        );
    }
}
