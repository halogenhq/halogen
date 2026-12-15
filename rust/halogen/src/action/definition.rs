use std::any::{Any, TypeId, type_name};
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::rate_limit::Limit;
use laravel::routing::RouteModel;
use laravel::time::ExactDuration;
use serde::Serialize;
use serde_json::{Map, Value};

use super::builtin::Replica;
use super::bulk::Titles;
use super::modal::{Modal, RecordModal};
use super::trigger::{Trigger, trigger_methods, trigger_style_methods};
use super::url::UrlFn;
use super::{Action, Footer, FooterAction, InputField, RecordAction};
use crate::form::{Form, FormComponent, FormData, IntoComponents, Step, Wizard};
use crate::i18n::Label;
use crate::model_column::IntoModelColumns;
use crate::resource::BoxFuture;
use crate::schema::{self, KeyBinding};
use crate::{Badge, Color, Icon, ModelColumn, ModelResource, Notification};

/// A closure that decides something about a record, such as whether it shows the action.
pub(super) type RecordFn<M> = dyn Fn(&M) -> bool + Send + Sync;

/// The input for a record and a user, `None` for a user of another type than the fill's.
pub(super) type AnyUserFill<M, I> = dyn Fn(&M, &dyn Any) -> Option<I> + Send + Sync;

/// The input that an action's modal opens with on a record, for a user of the type that `user` names.
pub(super) struct Fill<M, I> {
    pub(super) user: TypeId,
    pub(super) user_type: &'static str,
    pub(super) fill: Box<AnyUserFill<M, I>>,
}

/// A value that an action reads from a record.
type FromRecord<M, T> = dyn Fn(&M) -> T + Send + Sync;

/// The badge on an action's trigger for a user, read on each request.
pub(super) type UserBadgeFn<U> = dyn Fn(&U) -> BoxFuture<'static, Option<Badge>> + Send + Sync;

/// The badge for a user, `None` for a user of another type than the badge's.
type AnyUserBadge = dyn Fn(&dyn Any) -> Option<BoxFuture<'static, Option<Badge>>> + Send + Sync;

/// The badge that an action on no record reads for each request's user, a user of the type that
/// `user` names (see [`ActionDefinition::count_badge_with`]).
pub(super) struct CountBadge {
    user: TypeId,
    user_type: &'static str,
    badge: Box<AnyUserBadge>,
}

impl CountBadge {
    /// The badge, for the action `name` whose users are `U`, with its user's type checked once, at boot.
    ///
    /// # Panics
    ///
    /// When the badge reads another user than `U`.
    pub(super) fn erase<U: 'static>(self, name: &str) -> Box<UserBadgeFn<U>> {
        assert!(
            self.user == TypeId::of::<U>(),
            "the action `{name}`'s `count_badge_with` takes a `{}`, but its user is a `{}`",
            self.user_type,
            type_name::<U>(),
        );
        let (user_type, badge) = (self.user_type, self.badge);
        let name = name.to_owned();
        Box::new(move |user| {
            badge(user).unwrap_or_else(|| {
                let error = laravel::Error::msg(format!(
                    "the action `{name}`'s `count_badge_with` takes a `{user_type}`, not the panel's user"
                ));
                Box::pin(async move { Err(error) })
            })
        })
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
    pub fn set<C>(mut self, column: C, value: impl Into<C::Value>) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Serialize,
    {
        let value = serde_json::to_value(value.into())
            .unwrap_or_else(|error| panic!("the row patch's `{}` isn't JSON: {error}", column.name()));
        self.values.insert(column.name().to_owned(), value);
        self
    }
}

impl<M> Default for RowPatch<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// How a record action shows on each record: its label, icon, color and badge, and the values that
/// its row shows as it runs, from the record.
pub(super) struct PerRecord<M> {
    label: Option<Box<FromRecord<M, Label>>>,
    icon: Option<Box<FromRecord<M, Icon>>>,
    color: Option<Box<FromRecord<M, Color>>>,
    badge: Option<Box<FromRecord<M, Option<Badge>>>>,
    optimistic: Option<Box<FromRecord<M, RowPatch<M>>>>,
}

impl<M> Default for PerRecord<M> {
    fn default() -> Self {
        Self {
            label: None,
            icon: None,
            color: None,
            badge: None,
            optimistic: None,
        }
    }
}

impl<M> PerRecord<M> {
    fn is_set(&self) -> bool {
        self.label.is_some()
            || self.icon.is_some()
            || self.color.is_some()
            || self.badge.is_some()
            || self.optimistic.is_some()
    }

    /// Sets the keys of `state` that the action takes from `record`.
    pub(super) fn apply(&self, record: &M, state: &mut schema::RecordActionState) {
        state.label = self.label.as_ref().map(|label| label(record).text());
        state.icon = self.icon.as_ref().map(|icon| icon(record));
        state.color = self.color.as_ref().map(|color| color(record));
        state.badge = self
            .badge
            .as_ref()
            .and_then(|badge| badge(record))
            .map(Badge::into_schema);
        state.optimistic = self.optimistic.as_ref().map(|patch| patch(record).values);
    }
}

/// What a record shows of an action that the user may not run on it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Denied {
    /// Nothing: the record hides the action.
    #[default]
    Hidden,
    /// The action, disabled, with the denial as its tooltip.
    Tooltip,
    /// The action, whose trigger shows the denial as a danger toast instead of running it.
    Notification,
}

/// How a record shows an action that the user may not run on it, and with which message.
#[derive(Debug, Clone, Default)]
pub(super) struct Authorization {
    pub(super) denied: Denied,
    /// The message of a denial that gives none of its own.
    pub(super) message: Option<Label>,
}

impl Authorization {
    /// The message that a record shows of `access`'s denial: its own, or else the fallback, or none
    /// when the record hides the action. A denial gives no message of its own when the policy
    /// returned `false`, or denied with a status, such as a `404`, rather than with words.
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

/// A rate limit on an action's runs, and the toast of a run over it.
#[derive(Clone)]
pub(crate) struct RateLimit {
    pub(super) limit: Limit,
    pub(super) notification: Option<Arc<dyn Fn(ExactDuration) -> Notification + Send + Sync>>,
}

/// An action of [`extra_footer_action`](ActionDefinition::extra_footer_action), as the [`Footer`]
/// of its resource, which the parent's resource takes back by type.
pub(super) struct FooterEntry {
    pub(super) name: &'static str,
    pub(super) footer: Box<dyn Any + Send + Sync>,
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
    trigger: Trigger,
    pub(super) per_record: PerRecord<M>,
    requires_confirmation: bool,
    requires_password_confirmation: bool,
    pub(super) destructive: bool,
    pub(super) modal: Modal,
    pub(super) record_modal: RecordModal<M>,
    pub(super) form: Option<Form<I>>,
    has_steps: bool,
    pub(super) fill: Option<Fill<M, I>>,
    pub(super) footers: Vec<FooterEntry>,
    pub(super) visible: Option<Box<RecordFn<M>>>,
    pub(super) disabled: Option<Box<RecordFn<M>>>,
    pub(super) authorization: Authorization,
    deselect_records_after_completion: bool,
    pub(super) selected_records: Option<&'static str>,
    pub(super) in_modal: bool,
    pub(super) rate_limit: Option<RateLimit>,
    pub(super) count_badge: Option<CountBadge>,
    /// The page that a built-in action, such as `EditAction`, opens for a record instead of running.
    pub(super) url: Option<Box<UrlFn<M>>>,
    pub(super) key_bindings: Vec<KeyBinding>,
    pub(super) downloads: bool,
    pub(super) atomic: bool,
    pub(super) titles: Titles,
    pub(super) replica: Replica<M>,
    pub(super) requires_version: bool,
    /// The values that each row the action runs on shows at once (see [`ActionDefinition::optimistic`]).
    pub(super) optimistic: Option<Map<String, Value>>,
    pub(super) undoable: bool,
    pub(super) queued: bool,
    /// The write that `EditAction::save_with` or `DeleteAction::delete_with` puts in place of the model's.
    pub(super) write: Option<Box<dyn Any + Send + Sync>>,
}

impl<M, I> std::fmt::Debug for ActionDefinition<M, I> {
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
            .field("atomic", &self.atomic)
            .field("requires_version", &self.requires_version)
            .field("optimistic", &self.optimistic)
            .field("undoable", &self.undoable)
            .field("queued", &self.queued)
            .finish_non_exhaustive()
    }
}

impl<M: 'static, I: 'static> ActionDefinition<M, I> {
    /// The definition that an action's `definition` builds on.
    pub(super) fn new() -> Self {
        Self {
            trigger: Trigger::default(),
            per_record: PerRecord::default(),
            requires_confirmation: false,
            requires_password_confirmation: false,
            destructive: false,
            modal: Modal::default(),
            record_modal: RecordModal::default(),
            form: None,
            has_steps: false,
            fill: None,
            footers: Vec::new(),
            visible: None,
            disabled: None,
            authorization: Authorization::default(),
            deselect_records_after_completion: false,
            selected_records: None,
            in_modal: false,
            rate_limit: None,
            count_badge: None,
            url: None,
            key_bindings: Vec::new(),
            downloads: false,
            atomic: false,
            titles: Titles::default(),
            replica: Replica::default(),
            requires_version: false,
            optimistic: None,
            undoable: false,
            queued: false,
            write: None,
        }
    }

    trigger_methods!();

    trigger_style_methods!();

    /// The trigger's label on each record, in place of [`label`](Self::label), as one action that
    /// features a post or unfeatures it reads "Feature" or "Unfeature". The modal's heading follows
    /// it unless the modal sets its own. Only a record action has a record to read it from.
    pub fn label_with<L: Into<Label>>(mut self, label: impl Fn(&M) -> L + Send + Sync + 'static) -> Self {
        self.per_record.label = Some(Box::new(move |record| label(record).into()));
        self
    }

    /// The trigger's icon on each record, in place of [`icon`](Self::icon). Only a record action has a
    /// record to read it from.
    pub fn icon_with(mut self, icon: impl Fn(&M) -> Icon + Send + Sync + 'static) -> Self {
        self.per_record.icon = Some(Box::new(icon));
        self
    }

    /// The trigger's color on each record, in place of [`color`](Self::color). Only a record action
    /// has a record to read it from.
    pub fn color_with(mut self, color: impl Fn(&M) -> Color + Send + Sync + 'static) -> Self {
        self.per_record.color = Some(Box::new(color));
        self
    }

    /// The badge on the trigger's corner on each record, in place of
    /// [`count_badge`](Self::count_badge), or none. Only a record action has a record to read it
    /// from.
    pub fn badge_with(mut self, badge: impl Fn(&M) -> Option<Badge> + Send + Sync + 'static) -> Self {
        self.per_record.badge = Some(Box::new(badge));
        self
    }

    /// The badge on the trigger's corner for the request's user, in place of
    /// [`count_badge`](Self::count_badge), or none, read on each request, such as the count of the
    /// records that wait for them:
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
        self.count_badge = Some(CountBadge {
            user: TypeId::of::<U>(),
            user_type: type_name::<U>(),
            badge: Box::new(move |user| {
                let user = user.downcast_ref::<U>()?.clone();
                Some(Box::pin(badge(user)))
            }),
        });
        self
    }

    /// Asks the user to confirm before the action runs.
    pub fn requires_confirmation(mut self) -> Self {
        self.requires_confirmation = true;
        self
    }

    /// Marks the action as one that destroys or unlinks what it runs on, as the built-in delete,
    /// force delete, detach and dissociate actions do, so that a client that runs it without the
    /// panel's pages, such as an MCP client, asks before it does. The panel's own trigger asks only
    /// when [`requires_confirmation`](Self::requires_confirmation) says so.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// Runs the action only for a user who confirmed it's them within the panel's
    /// [`password_confirmation`](crate::Panel::password_confirmation) timeout, three hours unless set,
    /// as Laravel's `password.confirm` middleware asks: their password, or their second factor when
    /// they turned one on. A run without a recent confirmation runs nothing and leads to
    /// `{panel}/confirm-password`, which returns to the page once the user confirms, with a record
    /// action's modal open again on its record from the list. A request that expects JSON gets a
    /// `423` instead.
    pub fn requires_password_confirmation(mut self) -> Self {
        self.requires_password_confirmation = true;
        self
    }

    /// Adds fields to the modal that collects the action's input before it runs, bound to the
    /// input's typed keys, as in `TextInput::new(PublishInput::note)`. Pass a tuple of up to 32 to
    /// mix field types. The input is validated by the fields' rules, as a create form's.
    ///
    /// A relationship select, such as `Select::relationship(ChangeAuthorInput::user_id, User::name)`,
    /// chooses among the records that the resource's form offers on the column of the same name and
    /// title, so that the related resource's query scope and policy bound both alike. The panel
    /// fails to boot when the form has no such select.
    ///
    /// # Panics
    ///
    /// When the modal is a wizard of [`steps`](Self::steps).
    pub fn schema(mut self, components: impl IntoComponents<dyn FormComponent<I>>) -> Self {
        assert!(!self.has_steps, "an action's modal takes either `schema` or `steps`");
        self.form = Some(self.form.take().unwrap_or_default().components(components));
        self
    }

    /// Lays the modal's fields out in `steps`, a wizard that the user goes through one step at a
    /// time: "Next" opens the next step once the server finds the step's fields valid, over the
    /// Precognition protocol on the action's own endpoint, which runs nothing, and the last step
    /// runs the action. The modal keeps the open step to itself, out of the page's URL.
    ///
    /// ```ignore
    /// definition.steps([
    ///     Step::new("Event").schema((TextInput::new(ScheduleMeetupInput::title).required(),)),
    ///     Step::new("Time").schema((DateTimePicker::new(ScheduleMeetupInput::starts_at).required(),)),
    /// ])
    /// ```
    ///
    /// # Panics
    ///
    /// When the modal already has fields of [`schema`](Self::schema), or steps.
    pub fn steps(mut self, steps: impl IntoIterator<Item = Step<dyn FormComponent<I>>>) -> Self {
        assert!(
            self.form.is_none(),
            "an action's modal takes either `schema` or `steps`"
        );
        let wizard = steps.into_iter().fold(Wizard::new(), Wizard::step);
        self.form = Some(Form::new().components((wizard,)));
        self.has_steps = true;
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
    pub fn fill_with<U: 'static>(mut self, fill: impl Fn(&M, &U) -> I + Send + Sync + 'static) -> Self {
        self.fill = Some(Fill {
            user: TypeId::of::<U>(),
            user_type: std::any::type_name::<U>(),
            fill: Box::new(move |record, user| user.downcast_ref::<U>().map(|user| fill(record, user))),
        });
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
    pub fn extra_footer_action<A>(mut self) -> Self
    where
        A: FooterAction<I> + Action<A::Resource>,
        A::Resource: ModelResource<Model = M>,
    {
        assert!(
            self.footers.iter().all(|footer| footer.name != A::NAME),
            "the footer action `{}` is added twice",
            A::NAME,
        );
        let mut action = RecordAction::<A::Resource>::new::<A>(|definition| definition);
        action.schema.record_modal = true;
        self.footers.push(FooterEntry {
            name: A::NAME,
            footer: Box::new(Footer::<A::Resource, I> {
                action,
                fill: |record, user, parent| Ok(serde_json::to_value(A::fill(record, user, parent))?),
            }),
        });
        self
    }

    /// Shows the action only on the records for which `visible_with` is true. A request that runs it on
    /// another record is a `403`.
    pub fn visible_with(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.visible = Some(Box::new(visible));
        self
    }

    /// Disables the action on the records for which `disabled_with` is true. A request that runs it on
    /// one is a `403`.
    pub fn disabled_with(mut self, disabled: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.disabled = Some(Box::new(disabled));
        self
    }

    /// Shows the action disabled, with the message of `authorize`'s denial as its tooltip, on the
    /// records that the user may not run it on, instead of hiding it there. A denial without a
    /// message of its own, such as a policy's `false`, still hides it, unless
    /// [`authorization_message`](Self::authorization_message) gives one.
    pub fn authorization_tooltip(mut self) -> Self {
        self.authorization.denied = Denied::Tooltip;
        self
    }

    /// Shows the action on the records that the user may not run it on, instead of hiding it there,
    /// and shows the message of `authorize`'s denial as a danger toast when the user clicks it,
    /// without running it. A denial without a message of its own still hides it, unless
    /// [`authorization_message`](Self::authorization_message) gives one.
    pub fn authorization_notification(mut self) -> Self {
        self.authorization.denied = Denied::Notification;
        self
    }

    /// The message that [`authorization_tooltip`](Self::authorization_tooltip) and
    /// [`authorization_notification`](Self::authorization_notification) show for a denial that
    /// gives none of its own, such as a policy's `false`.
    pub fn authorization_message(mut self, message: impl Into<Label>) -> Self {
        self.authorization.message = Some(message.into());
        self
    }

    /// Clears the table's selection once the bulk action has run, as a bulk delete does. The
    /// selection stays by default, so that another bulk action can run on the same records.
    pub fn deselect_records_after_completion(mut self) -> Self {
        self.deselect_records_after_completion = true;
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
        self.selected_records = Some(ModelColumn::<I>::name(&field));
        self
    }

    /// Shows the record's View page in a modal over the current page instead of going to it, for the
    /// built-in `ViewAction`: `actions.add_with::<ViewAction>(|definition| definition.in_modal())`.
    pub fn in_modal(mut self) -> Self {
        self.in_modal = true;
        self
    }

    /// Lets each user run the action as often as `limit` allows, such as `Limit::per_minute(5)` or
    /// `Limit::per_day(3)`, on each record for a record action, counted by the framework's rate
    /// limiter in the default cache store. A run over the limit is a `429`, with a toast that tells
    /// when to try again, and the action doesn't run.
    pub fn rate_limit(mut self, limit: Limit) -> Self {
        let notification = self.rate_limit.take().and_then(|rate_limit| rate_limit.notification);
        self.rate_limit = Some(RateLimit { limit, notification });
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
    pub fn rate_limited_notification_with(
        mut self,
        notification: impl Fn(ExactDuration) -> Notification + Send + Sync + 'static,
    ) -> Self {
        let rate_limit = self
            .rate_limit
            .as_mut()
            .expect("`rate_limited_notification_with` follows `rate_limit`");
        rate_limit.notification = Some(Arc::new(notification));
        self
    }

    /// Lets the action's `handle` answer with a file, through
    /// [`ActionResult::download`](super::ActionResult::download), such as a statement that it writes
    /// as it streams. The run's request checks and validates the input as any run does, then sends
    /// the browser to a one-time link for the user, where the action runs and streams its file while
    /// the page stays as it is. Only a record action downloads.
    pub fn downloads(mut self) -> Self {
        self.downloads = true;
        self
    }

    /// Runs the bulk action on every selected record or on none: the records run in one
    /// transaction, and a record whose `handle` fails, with a [`Fail`](super::Fail) or any other
    /// error, rolls them all back. A [`Skip`](super::Skip) still skips its record alone.
    pub fn atomic(mut self) -> Self {
        self.atomic = true;
        self
    }

    /// Runs the action only on the record as the user saw it: a run carries the record's version as
    /// the page or the row showed it (D24), and the panel refuses a run on a record that changed
    /// since, before `handle`, so that nothing runs. A record action's run then shows "The post
    /// changed since you opened it." as a danger toast, worded with the resource's model label. A
    /// bulk action takes each selected row's version from the list and rejects a record that changed
    /// since, as "changed since you selected it", while the others run; it runs on the rows the user
    /// chose, never on every matching record, which carries no versions. A run that sends no version,
    /// as a save without one, isn't checked.
    pub fn requires_version(mut self) -> Self {
        self.requires_version = true;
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
        self.undoable = true;
        self
    }

    /// Runs the action on the queue rather than during the request, and shows its progress until it
    /// finishes. The request validates the input, authorizes the run and counts it against the
    /// [`rate_limit`](Self::rate_limit), then answers at once. The run's jobs authorize each record
    /// again, with the input validated again, as the user may have lost access since.
    ///
    /// A record action runs as one job. A bulk action freezes the selected keys and runs them in
    /// chunks of 100 records, one job each, and a bulk collection action
    /// runs as one job over every selected record that its user may run it on, under the same
    /// [`max_selectable_records`](crate::table::Table::max_selectable_records). The user can cancel
    /// the run while it goes, which skips the jobs that haven't started, and once it ends, a database
    /// notification sums up what it did, so the panel needs
    /// [`database_notifications`](crate::Panel::database_notifications). A queued action neither
    /// downloads, nor shows its outcome at once, nor offers an undo.
    pub fn queued(mut self) -> Self {
        self.queued = true;
        self
    }

    /// The title of a bulk action's toast when it ran on every selected record, in place of the
    /// panel's count of them. The toast's body still counts what it skipped.
    pub fn success_notification_title(mut self, title: impl Into<Label>) -> Self {
        self.titles.success = Some(title.into());
        self
    }

    /// The title of a bulk action's toast when it skipped or failed on some of the selected records,
    /// in place of the panel's count of them. The toast's body counts them by reason.
    pub fn failure_notification_title(mut self, title: impl Into<Label>) -> Self {
        self.titles.failure = Some(title.into());
        self
    }

    /// Leaves the `columns`'s values out of the copy that the built-in
    /// [`ReplicateAction`](super::ReplicateAction) makes, so that the form's defaults, or
    /// [`mutate_record_data_with`](Self::mutate_record_data_with), fill them, as in
    /// `excluded_attributes((Meetup::slides,))`.
    pub fn excluded_attributes(mut self, columns: impl IntoModelColumns<M>) -> Self {
        self.replica.excluded.extend(columns.into_names());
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
    pub fn mutate_record_data_with(mut self, mutate: impl Fn(&mut FormData<M>, &M) + Send + Sync + 'static) -> Self {
        self.replica.mutate = Some(Box::new(mutate));
        self
    }

    /// Opens `url`'s page for a record instead of running the action, as the built-in `EditAction`
    /// opens the edit page. A request that runs the action anyway still runs its `handle`.
    pub(super) fn url_with(mut self, url: impl Fn(&M) -> Option<String> + Send + Sync + 'static) -> Self {
        self.url = Some(Box::new(url));
        self
    }

    /// The action's schema, named `name`, as every record shows it.
    ///
    /// # Panics
    ///
    /// When the definition fills its modal from a record, words it, draws its trigger or shows
    /// content per record, offers footer actions or reads the selection, which only a record action
    /// has: a record action takes them out first.
    pub(super) fn to_schema(&self, name: &str) -> schema::Action {
        assert!(
            self.fill.is_none()
                && !self.record_modal.is_set()
                && self.footers.is_empty()
                && !self.per_record.is_set()
                && self.selected_records.is_none(),
            "the action `{name}` has no one record for `fill_with`, `content`, `modal_heading_with`, \
             `modal_description_with`, `extra_footer_action`, `label_with`, `icon_with`, `color_with`, \
             `badge_with`, `optimistic_with` or `access_selected_records`: only a record action has one",
        );
        assert!(
            self.count_badge.is_none(),
            "the action `{name}` reads its badge per request with `count_badge_with`, which only a resource's or a \
             page's action on no record does: a record action reads one per record with `badge_with`",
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
}

impl<M, I> ActionDefinition<M, I> {
    /// The words that the definition gives the action, which [`localized`] words in each request's
    /// locale.
    pub(super) fn words(&self) -> Words {
        Words {
            modal_heading: self.modal.heading.clone(),
            modal_description: self.modal.description.clone(),
            modal_submit_action_label: self.modal.submit_action_label.clone(),
            ..self.trigger.words()
        }
    }

    /// Whether the rows show the run's outcome at once, with [`optimistic`](ActionDefinition::optimistic)
    /// or [`optimistic_with`](ActionDefinition::optimistic_with).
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
        self.optimistic = Some(patch.values);
        self.per_record.optimistic = None;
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
        self.per_record.optimistic = Some(Box::new(patch));
        self.optimistic = None;
        self.requires_version = true;
        self
    }
}

/// The words that an action shows: its trigger's label and tooltip, and its modal's heading,
/// description and submit label, each words or a catalog's key.
#[derive(Debug, Clone, Default)]
pub(crate) struct Words {
    pub(crate) label: Option<Label>,
    pub(crate) tooltip: Option<Label>,
    pub(crate) modal_heading: Option<Label>,
    pub(crate) modal_description: Option<Label>,
    pub(crate) modal_submit_action_label: Option<Label>,
}

/// `schema`, which an action's definition builds once, as the panel boots, with its `words` worded in
/// the request's locale, as a label from a catalog's key is.
pub(super) fn localized(mut schema: schema::Action, words: &Words) -> schema::Action {
    let text = |label: &Option<Label>| label.as_ref().map(Label::text);
    if let Some(label) = &words.label {
        schema.label = label.text();
    }
    if words.tooltip.is_some() {
        schema.tooltip = text(&words.tooltip);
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

/// A kebab-case name as a sentence, as Filament labels an action by its name: `publish-selected`
/// is "Publish selected".
fn default_label(name: &str) -> String {
    let words = name.replace('-', " ");
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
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
            serde_json::to_value(definition.to_schema("publish")).unwrap(),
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
        let view = |definition: ActionDefinition<()>| serde_json::to_value(definition.to_schema("publish")).unwrap();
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

        let schema = |definition: ActionDefinition<()>| serde_json::to_value(definition.to_schema("pending")).unwrap();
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
            .to_schema("pin");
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
        assert!(definition.requires_version);
        let mut state = schema::RecordActionState::default();
        definition.per_record.apply(&(), &mut state);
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
            .to_schema("mark-as-spam");
    }

    #[test]
    fn a_fixed_patch_shows_on_every_row_without_a_version() {
        let schema = ActionDefinition::<(), ()>::new()
            .label("Approve")
            .optimistic(RowPatch::new().set(Status, "approved"))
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
            .to_schema("approve");
        assert!(required.requires_version);
    }

    #[test]
    fn a_fixed_patch_and_a_patch_per_record_replace_each_other() {
        let fixed = ActionDefinition::<(), ()>::new()
            .optimistic_with(|()| RowPatch::new().set(Status, "spam"))
            .optimistic(RowPatch::new().set(Status, "approved"));
        assert!(fixed.per_record.optimistic.is_none());
        assert!(fixed.is_optimistic());
        let per_record = ActionDefinition::<(), ()>::new()
            .optimistic(RowPatch::new().set(Status, "approved"))
            .optimistic_with(|()| RowPatch::new().set(Status, "spam"));
        assert!(per_record.optimistic.is_none());
        assert!(per_record.is_optimistic());
    }

    #[test]
    #[should_panic(expected = "show its outcome at once")]
    fn a_queued_action_shows_no_fixed_patch() {
        let definition = ActionDefinition::<(), ()>::new()
            .optimistic(RowPatch::new().set(Status, "approved"))
            .queued();
        super::super::queued::assert_queueable("approve-selected", &definition);
    }

    #[test]
    #[should_panic(expected = "no row to show its outcome in at once")]
    fn an_action_on_no_record_shows_no_patch() {
        let _ = super::super::RecordLessAction::<()>::defined(
            "sync-partner-feed",
            "SyncPartnerFeed",
            ActionDefinition::<(), ()>::new().optimistic(RowPatch::new().set(Status, "synced")),
        );
    }

    #[test]
    fn a_rate_limit_takes_any_limit_and_keeps_its_toast() {
        let toast = |_| Notification::new("Three a day");
        let definition = ActionDefinition::<(), ()>::new()
            .rate_limit(Limit::per_minute(5))
            .rate_limited_notification_with(toast)
            .rate_limit(Limit::per_day(3));
        let rate_limit = definition.rate_limit.unwrap();
        assert_eq!(rate_limit.limit, Limit::per_day(3));
        let wait = ExactDuration::from(std::time::Duration::from_secs(60));
        assert_eq!(
            rate_limit.notification.map(|toast| toast(wait)),
            Some(Notification::new("Three a day"))
        );
    }

    #[test]
    #[should_panic(expected = "`rate_limited_notification_with` follows `rate_limit`")]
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

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    fn an_actions_words_follow_the_requests_locale(_app: laravel::Application) {
        let definition = ActionDefinition::<(), ()>::new()
            .label(crate::i18n::TestCatalog::Calendar)
            .tooltip(crate::i18n::TestCatalog::Calendar)
            .modal_heading(crate::i18n::TestCatalog::Calendar)
            .modal_description("Plan the week.")
            .modal_submit_action_label(crate::i18n::TestCatalog::Calendar);
        let schema = definition.to_schema("open-calendar");
        assert_eq!(schema.modal_heading.as_deref(), Some("Calendar"));
        crate::i18n::set_locale("vi");
        let localized = localized(schema, &definition.words());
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
