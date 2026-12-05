use std::any::Any;
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use serde_json::{Map, Value};

use super::builtin::assert_not_builtin;
use super::definition::RecordFn;
use super::record_less::{RecordLessAction, ResourceAction};
use super::trigger::{Trigger, trigger_methods, trigger_style_methods};
use super::{
    ActionDefinition, ActionName, ActionResult, Input, RateLimit, Relationships, assert_new, check_modal,
    find_record_less, modal_for, record_less_states, throttle, validate,
};
use crate::form::Form;
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::resource::{BoxFuture, ModelResource};
use crate::schema::{self, BuiltinActionName};

/// How many selected records a bulk action loads at once.
pub const BULK_CHUNK: usize = 100;

/// An action on the selected records of the resource `R`, such as publishing the selected posts. It
/// is declared as an [`Action`](super::Action) is, and runs on each record on its own:
///
/// ```ignore
/// #[derive(Action)]
/// pub struct PublishSelected;
///
/// impl BulkAction<PostResource> for PublishSelected {
///     type Input = ();
///
///     fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
///         definition.icon(Icon::Send).requires_confirmation().visible(|post| !post.published)
///     }
///
///     async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
///         Ok(PostPolicy::publish(user, post))
///     }
///
///     async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
///         post.update().published(true).await
///     }
/// }
/// ```
///
/// The panel authorizes each record: a record that `authorize` denies, or that the definition's
/// `visible` hides or `disabled` disables, is skipped rather than failing the run, and only a record
/// that allows one of the table's bulk actions can be selected. Each record runs in its own
/// transaction, when the panel has them, and dispatches
/// [`BulkActionRan`](crate::events::BulkActionRan); an error from `handle` rolls that record back and
/// counts it as failed. The toast then sums up the [`BulkOutcome`].
///
/// The input is validated once, and is `Serialize` and `DeserializeOwned` so that a queued bulk
/// action can carry it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a bulk action of `{R}`",
    label = "no `impl halogen::action::BulkAction<{R}>` for this type",
    note = "implement `halogen::action::BulkAction<{R}>` for `{Self}`, and add it to the resource's `toolbar_actions`"
)]
pub trait BulkAction<R: ModelResource>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives for every record.
    type Input: Input + Sync;

    /// How the action shows, as [`Action::definition`](super::Action::definition) does. Its
    /// `visible` and `disabled` closures skip the records they hide or disable.
    fn definition(definition: ActionDefinition<R::Model, Self::Input>) -> ActionDefinition<R::Model, Self::Input>;

    /// Whether `user` may run the action on `record`.
    fn authorize(user: &R::User, record: &R::Model) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action on `record`, one of the selected records, with the modal's validated `input`.
    fn handle(
        record: &mut R::Model,
        user: &R::User,
        input: &Self::Input,
    ) -> impl Future<Output = laravel::Result<()>> + Send;
}

/// An action on the selected records of the resource `R` that handles them together, once, such as
/// emailing the selected subscribers in one message. It is declared as a [`BulkAction`] is, and its
/// `handle` receives every selected record that the user may run it on:
///
/// ```ignore
/// impl BulkCollectionAction<SubscriberResource> for EmailSelected {
///     type Input = EmailInput;
///
///     fn definition(definition: ActionDefinition<Subscriber, EmailInput>) -> ActionDefinition<Subscriber, EmailInput> {
///         definition.label("Email the selected subscribers").schema((TextInput::new(EmailInput::subject),))
///     }
///
///     async fn authorize(user: &User, subscriber: &Subscriber) -> laravel::Result<Access> {
///         Ok(SubscriberPolicy::update(user, subscriber))
///     }
///
///     async fn handle(subscribers: &mut [Subscriber], _user: &User, input: &EmailInput) -> laravel::Result<ActionResult> {
///         mail::to(subscribers).send(Announcement::new(&input.subject)).await?;
///         Ok(ActionResult::success(format!("Emailed {} subscribers.", subscribers.len())))
///     }
/// }
/// ```
///
/// The panel authorizes each record as it does a bulk action's, under the same selection cap, then
/// reads the allowed records again, locked, in one transaction when the panel has them, and runs
/// `handle` on them once. Each record dispatches [`BulkActionRan`](crate::events::BulkActionRan)
/// with what `handle` changed in it. `handle`'s result is the run's toast and redirect; without a
/// toast of its own, the toast counts the records. An error from `handle` rolls every record back.
///
/// The input is `Serialize` and `DeserializeOwned` so that a queued bulk action can carry it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a bulk collection action of `{R}`",
    label = "no `impl halogen::action::BulkCollectionAction<{R}>` for this type",
    note = "implement `halogen::action::BulkCollectionAction<{R}>` for `{Self}`, and add it to the resource's \
            `toolbar_actions` with `add_collection`"
)]
pub trait BulkCollectionAction<R: ModelResource>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives.
    type Input: Input + Sync;

    /// How the action shows, as [`BulkAction::definition`] does.
    fn definition(definition: ActionDefinition<R::Model, Self::Input>) -> ActionDefinition<R::Model, Self::Input>;

    /// Whether `user` may run the action on `record`, which leaves the records it denies out of the
    /// set that `handle` receives.
    fn authorize(user: &R::User, record: &R::Model) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action on `records`, the selected records that the user may run it on, with the
    /// modal's validated `input`.
    fn handle(
        records: &mut [R::Model],
        user: &R::User,
        input: &Self::Input,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// Skips one record of a bulk action's run, for its `reason`, as a [`BulkAction`]'s `handle` returns
/// it: `return Err(Skip("not ready".into()).into())`. The record's writes roll back, and the toast
/// counts the records each reason skipped, such as "3 not ready". The reason reads after a count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skip(pub String);

/// Fails one record of a bulk action's run, for its `reason`, as [`Skip`] skips one: its writes roll
/// back, and the toast counts the records each reason failed, such as "1 failed: the mail server
/// refused it". Any other error of `handle` fails its record too, without a reason. In an
/// [`atomic`](ActionDefinition::atomic) run, a failure rolls every record back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fail(pub String);

impl std::fmt::Display for Skip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Skip {}

impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Fail {}

/// How a run of a bulk action went: of the `total` selected records, how many it ran on and how many
/// failed, and why. The others were skipped.
#[derive(Debug, Default)]
pub struct BulkOutcome {
    /// How many records were selected.
    pub total: u64,
    /// How many records the action ran on.
    pub succeeded: u64,
    /// How many records the action failed on.
    pub failed: u64,
    /// How many records each [`Skip`] and [`Fail`] reason held back, in the order the run first gave
    /// them.
    pub reasons: Vec<BulkReason>,
    /// The result of a [`BulkCollectionAction`]'s `handle`, which words the run's toast.
    pub(crate) result: Option<ActionResult>,
    pub(crate) titles: Titles,
}

/// How many records of a bulk action's run one reason skipped or failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkReason {
    /// Whether the reason failed its records, rather than skipping them.
    pub failed: bool,
    /// The reason, as [`Skip`] or [`Fail`] gave it.
    pub reason: String,
    /// How many records it held back.
    pub count: u64,
}

/// The titles of a bulk action's toast, which its definition's
/// [`success_notification_title`](ActionDefinition::success_notification_title) and
/// [`failure_notification_title`](ActionDefinition::failure_notification_title) set.
#[derive(Debug, Clone, Default)]
pub(crate) struct Titles {
    pub(crate) success: Option<Label>,
    pub(crate) failure: Option<Label>,
}

impl Titles {
    /// Whether neither title is set.
    pub(crate) fn is_empty(&self) -> bool {
        self.success.is_none() && self.failure.is_none()
    }
}

impl BulkOutcome {
    /// The outcome of a run on `total` selected records, before it runs on any.
    pub fn new(total: usize) -> Self {
        Self {
            total: total as u64,
            ..Self::default()
        }
    }

    /// The records that the run didn't write: those it skipped, because their keys were invalid or
    /// out of the user's reach, the action doesn't allow them, or `handle` skipped them, and those it
    /// failed on.
    pub fn unprocessed(&self) -> u64 {
        self.total - self.succeeded
    }

    /// Counts the run on one record: `Ok(true)` when the action ran on it, `Ok(false)` when it
    /// doesn't allow it, and an error, a [`Skip`] or a [`Fail`] with its reason, or any other as a
    /// failure without one.
    pub fn record(&mut self, ran: laravel::Result<bool>) {
        match ran {
            Ok(true) => self.succeeded += 1,
            Ok(false) => {}
            Err(error) => match (error.downcast_ref::<Skip>(), error.downcast_ref::<Fail>()) {
                (Some(Skip(reason)), _) => self.add_reason(false, reason, 1),
                (_, Some(Fail(reason))) => {
                    self.failed += 1;
                    self.add_reason(true, reason, 1);
                }
                _ => self.failed += 1,
            },
        }
    }

    /// Counts a [`BulkCollectionAction`]'s run, whose `handle` ran on `count` records together and
    /// gave `result`.
    pub fn collect(&mut self, count: usize, result: ActionResult) {
        self.succeeded = count as u64;
        self.result = Some(result);
    }

    /// Counts an [`atomic`](ActionDefinition::atomic) run that `error` rolled back, or a collection
    /// run whose `handle` failed: none of its records was written, and the `count` records that it
    /// didn't skip failed, for `error`'s reason when it is a [`Fail`] or a client error, such as
    /// `abort_with(409, "..")`.
    pub fn roll_back(&mut self, count: u64, error: &laravel::Error) {
        self.succeeded = 0;
        self.failed += count;
        let reason = match error.downcast_ref::<Fail>() {
            Some(Fail(reason)) => Some(reason.clone()),
            None => error.status().is_client_error().then(|| error.to_string()),
        };
        if let Some(reason) = reason {
            self.add_reason(true, &reason, count.max(1));
        }
    }

    fn add_reason(&mut self, failed: bool, reason: &str, count: u64) {
        match self
            .reasons
            .iter_mut()
            .find(|known| known.failed == failed && known.reason == reason)
        {
            Some(known) => known.count += count,
            None => self.reasons.push(BulkReason {
                failed,
                reason: reason.to_owned(),
                count,
            }),
        }
    }
}

/// The actions of the resource `R` in its table's toolbar, in the order the toolbar shows them: bulk
/// actions, which run on the selected records and stay disabled until some are, groups of them in a
/// dropdown menu, and actions that run on no record.
pub struct BulkActions<R: ModelResource> {
    entries: Vec<BulkEntry<R>>,
}

enum BulkEntry<R: ModelResource> {
    Action(Box<BulkRecordAction<R>>),
    Group(BulkActionGroup<R>),
    RecordLess(Box<RecordLessAction<R::User>>),
}

impl<R: ModelResource> BulkActions<R> {
    /// No bulk actions.
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    /// Adds the bulk action `A`.
    ///
    /// # Panics
    ///
    /// When the resource has a bulk action of the same name, and when the action's modal can't be
    /// submitted, as [`Actions::add`](super::Actions::add) checks.
    pub fn add<A: BulkAction<R>>(mut self) -> Self {
        assert_new_bulk(self.names(), A::NAME);
        self.entries
            .push(BulkEntry::Action(Box::new(BulkRecordAction::new::<A>())));
        self
    }

    /// Adds the bulk collection action `A`, whose `handle` runs once on every selected record that
    /// allows it.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    pub fn add_collection<A: BulkCollectionAction<R>>(mut self) -> Self {
        assert_new_bulk(self.names(), A::NAME);
        self.entries
            .push(BulkEntry::Action(Box::new(BulkRecordAction::new_collection::<A>())));
        self
    }

    /// Adds the resource action `A`, which runs on no record, beside the bulk actions.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    pub fn add_resource_action<A: ResourceAction<R>>(self) -> Self {
        self.add_record_less(RecordLessAction::resource::<A, R>())
    }

    /// Adds the export that the resource's `fn export` configures, as
    /// [`Actions::add_export`](super::Actions::add_export) does to a page's header.
    ///
    /// # Panics
    ///
    /// When the toolbar shows the export already.
    pub fn add_export(self) -> Self {
        self.add_record_less(RecordLessAction::builtin(BuiltinActionName::Export))
    }

    /// Adds the import that the resource's `fn import` configures, as
    /// [`Actions::add_import`](super::Actions::add_import) does to a page's header.
    ///
    /// # Panics
    ///
    /// When the toolbar shows the import already.
    pub fn add_import(self) -> Self {
        self.add_record_less(RecordLessAction::builtin(BuiltinActionName::Import))
    }

    fn add_record_less(mut self, action: RecordLessAction<R::User>) -> Self {
        assert_new(self.names(), action.name());
        self.entries.push(BulkEntry::RecordLess(Box::new(action)));
        self
    }

    /// Adds `group`, whose actions show in one dropdown menu.
    ///
    /// # Panics
    ///
    /// When the resource has a bulk action of the same name as one of the group's.
    pub fn group(mut self, group: BulkActionGroup<R>) -> Self {
        for action in &group.actions {
            assert_new_bulk(self.names(), action.name());
        }
        self.entries.push(BulkEntry::Group(group));
        self
    }

    /// The actions as the table's `toolbarActions`, with every field of their modals.
    pub fn to_schema(&self) -> Vec<schema::ActionItem> {
        self.entries
            .iter()
            .map(|entry| match entry {
                BulkEntry::Action(action) => action.schema.clone().into(),
                BulkEntry::Group(group) => schema::ActionItem::Group(group.to_schema()),
                BulkEntry::RecordLess(action) => action.schema.clone().into(),
            })
            .collect()
    }

    /// The actions as `user` sees them, as [`Actions::to_schema_for`](super::Actions::to_schema_for)
    /// tells.
    pub async fn to_schema_for(&self, user: &R::User) -> laravel::Result<Vec<schema::ActionItem>> {
        let mut items = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            items.push(match entry {
                BulkEntry::Action(action) => action.schema_for(user).await?.into(),
                BulkEntry::Group(group) => {
                    let mut item = schema::ActionItem::Group(group.to_schema());
                    for (action, schema) in group.actions.iter().zip(item.actions_mut()) {
                        *schema = action.schema_for(user).await?;
                    }
                    item
                }
                BulkEntry::RecordLess(action) => action.schema_for(user).await?.into(),
            });
        }
        Ok(items)
    }

    /// The bulk action named `name`, in a group or not. An unknown name is a `404`.
    pub fn find(&self, name: &str) -> laravel::Result<&BulkRecordAction<R>> {
        self.actions()
            .find(|action| action.name() == name)
            .ok_or_else(|| laravel::abort(404))
    }

    /// The names of the bulk actions that `record` allows `user` to run on it.
    pub async fn allowed(&self, user: &R::User, record: &R::Model) -> laravel::Result<Vec<String>> {
        let mut names = Vec::new();
        for action in self.actions() {
            if action.allows(user, record).await? {
                names.push(action.name().to_owned());
            }
        }
        Ok(names)
    }

    /// What each action of the toolbar that runs on no record is for `user`, by name: those that the
    /// user may not run are left out.
    pub async fn record_less_states(
        &self,
        user: &R::User,
    ) -> laravel::Result<std::collections::BTreeMap<String, schema::RecordActionState>> {
        record_less_states(self.record_less(), user).await
    }

    /// The action of the toolbar named `name` that runs on no record and on the server. Any other
    /// name is a `404`.
    pub fn find_record_less(&self, name: &str) -> laravel::Result<&RecordLessAction<R::User>> {
        find_record_less(self.record_less(), name)
    }

    /// Whether the toolbar shows the built-in action `name`, such as the export.
    pub fn has_builtin(&self, name: BuiltinActionName) -> bool {
        self.names().any(|action| action == name.as_str())
    }

    /// Every bulk action, in groups or not.
    fn actions(&self) -> impl Iterator<Item = &BulkRecordAction<R>> {
        self.entries.iter().flat_map(|entry| match entry {
            BulkEntry::Action(action) => std::slice::from_ref(&**action),
            BulkEntry::Group(group) => &group.actions[..],
            BulkEntry::RecordLess(_) => &[],
        })
    }

    /// Every action that runs on no record.
    fn record_less(&self) -> impl Iterator<Item = &RecordLessAction<R::User>> {
        self.entries.iter().filter_map(|entry| match entry {
            BulkEntry::RecordLess(action) => Some(&**action),
            _ => None,
        })
    }

    /// The name of every action.
    fn names(&self) -> impl Iterator<Item = &str> {
        self.actions()
            .map(BulkRecordAction::name)
            .chain(self.record_less().map(RecordLessAction::name))
    }
}

/// Asserts that no bulk action of `names` is named `name`, so that each name finds one action.
fn assert_new_bulk<'a>(mut names: impl Iterator<Item = &'a str>, name: &str) {
    assert!(
        names.all(|other| other != name),
        "the bulk action `{name}` is added twice",
    );
}

/// Bulk actions shown together in one dropdown menu of the table's selection, whose trigger is a
/// "Bulk actions" button unless its [`label`](Self::label), [`icon`](Self::icon) or view says
/// otherwise.
///
/// ```ignore
/// actions.group(BulkActionGroup::new().add::<PublishSelected>().add::<DeleteBulkAction>())
/// ```
pub struct BulkActionGroup<R: ModelResource> {
    trigger: Trigger,
    actions: Vec<BulkRecordAction<R>>,
}

impl<R: ModelResource> BulkActionGroup<R> {
    /// A group with no actions.
    pub fn new() -> Self {
        Self {
            trigger: Trigger::default(),
            actions: Vec::new(),
        }
    }

    trigger_methods!();

    trigger_style_methods!();

    /// Adds the bulk action `A` to the menu.
    ///
    /// # Panics
    ///
    /// As [`BulkActions::add`] does.
    pub fn add<A: BulkAction<R>>(mut self) -> Self {
        assert_new_bulk(self.actions.iter().map(BulkRecordAction::name), A::NAME);
        self.actions.push(BulkRecordAction::new::<A>());
        self
    }

    /// Adds the bulk collection action `A` to the menu.
    ///
    /// # Panics
    ///
    /// As [`BulkActions::add`] does.
    pub fn add_collection<A: BulkCollectionAction<R>>(mut self) -> Self {
        assert_new_bulk(self.actions.iter().map(BulkRecordAction::name), A::NAME);
        self.actions.push(BulkRecordAction::new_collection::<A>());
        self
    }

    fn to_schema(&self) -> schema::ActionGroup {
        schema::ActionGroup {
            group: self.actions.iter().map(|action| action.schema.clone().into()).collect(),
            ..self.trigger.to_group()
        }
    }
}

impl<R: ModelResource> Default for BulkActionGroup<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: ModelResource> Default for BulkActions<R> {
    fn default() -> Self {
        Self::new()
    }
}

/// A bulk action that [`BulkActions::add`] or [`BulkActions::add_collection`] registered, with its
/// type erased.
pub struct BulkRecordAction<R: ModelResource> {
    schema: schema::Action,
    visible: Option<Box<RecordFn<R::Model>>>,
    disabled: Option<Box<RecordFn<R::Model>>>,
    rate_limit: Option<RateLimit>,
    atomic: bool,
    titles: Titles,
    runner: Box<dyn BulkRunner<R>>,
}

impl<R: ModelResource> BulkRecordAction<R> {
    fn new<A: BulkAction<R>>() -> Self {
        assert_not_builtin::<A>(A::NAME);
        let mut definition = A::definition(ActionDefinition::new());
        let schema = checked_schema(A::NAME, &definition);
        let runner = Box::new(Typed::<A, R> {
            form: definition.form.take(),
            action: PhantomData,
        });
        Self::erase(schema, definition, runner)
    }

    fn new_collection<A: BulkCollectionAction<R>>() -> Self {
        assert_not_builtin::<A>(A::NAME);
        let mut definition = A::definition(ActionDefinition::new());
        assert!(
            !definition.atomic,
            "the bulk collection action `{}` is atomic already: its `handle` runs once, in one transaction",
            A::NAME,
        );
        let schema = checked_schema(A::NAME, &definition);
        let runner = Box::new(Collected::<A, R> {
            form: definition.form.take(),
            action: PhantomData,
        });
        Self::erase(schema, definition, runner)
    }

    /// # Panics
    ///
    /// When the definition downloads or makes a copy, which only a record action does.
    fn erase<I>(
        schema: schema::Action,
        definition: ActionDefinition<R::Model, I>,
        runner: Box<dyn BulkRunner<R>>,
    ) -> Self {
        assert!(
            !definition.downloads && !definition.replica.is_set(),
            "the bulk action `{}` runs on the selected records: only a record action downloads or makes a copy",
            schema.name,
        );
        Self {
            schema,
            visible: definition.visible,
            disabled: definition.disabled,
            rate_limit: definition.rate_limit,
            atomic: definition.atomic,
            titles: definition.titles,
            runner,
        }
    }

    /// The action's wire name, such as `publish-selected`.
    pub fn name(&self) -> &str {
        &self.schema.name
    }

    /// The action's schema, with its modal as `user` may see it.
    async fn schema_for(&self, user: &R::User) -> laravel::Result<schema::Action> {
        let mut schema = self.schema.clone();
        schema.schema = self.runner.modal_for(user).await?;
        Ok(schema)
    }

    /// Whether `user` may run the action on `record`: its `visible` closure shows it, its
    /// `disabled` closure doesn't disable it, and `authorize` allows it.
    pub async fn allows(&self, user: &R::User, record: &R::Model) -> laravel::Result<bool> {
        let shown = self.visible.as_ref().is_none_or(|visible| visible(record))
            && !self.disabled.as_ref().is_some_and(|disabled| disabled(record));
        Ok(shown && self.runner.authorize(user, record).await?.allowed())
    }

    /// Validates `input` against the action's modal, and checks its relationship selects against
    /// `relationships`, once for every record that the run then runs on.
    pub async fn prepare(
        &self,
        user: &R::User,
        input: Map<String, Value>,
        relationships: &Relationships<'_, R::User>,
    ) -> laravel::Result<BulkRun<'_, R>> {
        Ok(BulkRun {
            action: self,
            input: self.runner.prepare(user, input, relationships).await?,
        })
    }
}

impl<R: ModelResource<User: PanelUser>> BulkRecordAction<R> {
    /// Counts a run by `user` on the selected records of the resource `slug`, whichever they are,
    /// against the action's [`rate_limit`](ActionDefinition::rate_limit). A run over it is a `429`.
    pub async fn throttle(&self, user: &R::User, slug: &str) -> laravel::Result<()> {
        throttle(self.rate_limit.as_ref(), user, &format!("{slug}|{}", self.name())).await
    }
}

/// The schema of the bulk action `name`, once its modal is checked.
///
/// # Panics
///
/// As [`check_modal`] does.
fn checked_schema<M: 'static, I: 'static>(name: &str, definition: &ActionDefinition<M, I>) -> schema::Action {
    check_modal(name, definition.form.as_ref());
    definition.to_schema(name)
}

/// A run of a bulk action, with its validated input, which [`BulkRecordAction::prepare`] starts.
pub struct BulkRun<'a, R: ModelResource> {
    action: &'a BulkRecordAction<R>,
    input: Box<dyn Any + Send + Sync>,
}

impl<R: ModelResource> BulkRun<'_, R> {
    /// The action's wire name.
    pub fn name(&self) -> &str {
        self.action.name()
    }

    /// Whether the action is a [`BulkCollectionAction`], which [`run_all`](Self::run_all) runs on
    /// every allowed record at once rather than [`run`](Self::run) on each.
    pub fn handles_all(&self) -> bool {
        self.action.runner.handles_all()
    }

    /// Whether the run writes every record or none, in one transaction (see
    /// [`ActionDefinition::atomic`]).
    pub fn is_atomic(&self) -> bool {
        self.action.atomic
    }

    /// The outcome of the run on `total` selected records, before it runs on any, with the
    /// action's toast titles.
    pub fn outcome(&self, total: usize) -> BulkOutcome {
        BulkOutcome {
            titles: self.action.titles.clone(),
            ..BulkOutcome::new(total)
        }
    }

    /// Whether `user` may run the action on `record`.
    pub async fn allows(&self, user: &R::User, record: &R::Model) -> laravel::Result<bool> {
        self.action.allows(user, record).await
    }

    /// Runs the action on `record`, which [`allows`](Self::allows) it.
    pub async fn run(&self, user: &R::User, record: &mut R::Model) -> laravel::Result<()> {
        self.action.runner.run(user, record, &*self.input).await
    }

    /// Runs a [`BulkCollectionAction`] once on `records`, which [`allows`](Self::allows) each.
    pub async fn run_all(&self, user: &R::User, records: &mut [R::Model]) -> laravel::Result<ActionResult> {
        self.action.runner.run_all(user, records, &*self.input).await
    }
}

/// The typed half of a [`BulkRecordAction`]: a [`BulkAction`]'s runs on each record, or a
/// [`BulkCollectionAction`]'s on all of them.
trait BulkRunner<R: ModelResource>: Send + Sync {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access>;

    fn modal_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Option<Vec<schema::Component>>>;

    fn prepare<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, Box<dyn Any + Send + Sync>>;

    fn handles_all(&self) -> bool;

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, ()>;

    fn run_all<'a>(
        &'a self,
        user: &'a R::User,
        records: &'a mut [R::Model],
        input: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, ActionResult>;
}

/// The input that `prepare` decoded for the action, whose type the run knows.
fn typed<I: 'static>(input: &(dyn Any + Send + Sync)) -> &I {
    input
        .downcast_ref::<I>()
        .expect("a run's input is its action's, which `prepare` decoded")
}

/// Validates `input` against `form`, as a run's `prepare` does, into the action's input.
fn prepare<'a, I: Input + Sync, U: Send + Sync + 'static>(
    form: Option<&'a Form<I>>,
    user: &'a U,
    input: Map<String, Value>,
    relationships: &'a Relationships<'a, U>,
) -> BoxFuture<'a, Box<dyn Any + Send + Sync>> {
    Box::pin(async move {
        let input: I = validate(form, user, input, relationships).await?;
        Ok(Box::new(input) as Box<dyn Any + Send + Sync>)
    })
}

/// The error of a run of the other kind of bulk action than the runner's, which `BulkRun`'s callers
/// never make.
fn wrong_kind<T>(name: &str) -> laravel::Result<T> {
    Err(laravel::Error::msg(format!(
        "the bulk action `{name}` doesn't run that way"
    )))
}

struct Typed<A: BulkAction<R>, R: ModelResource> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, R)>,
}

impl<A: BulkAction<R>, R: ModelResource> BulkRunner<R> for Typed<A, R> {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user, record))
    }

    fn modal_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(modal_for(self.form.as_ref(), user))
    }

    fn prepare<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, Box<dyn Any + Send + Sync>> {
        prepare(self.form.as_ref(), user, input, relationships)
    }

    fn handles_all(&self) -> bool {
        false
    }

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, ()> {
        Box::pin(A::handle(record, user, typed(input)))
    }

    fn run_all<'a>(
        &'a self,
        _user: &'a R::User,
        _records: &'a mut [R::Model],
        _input: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(async { wrong_kind(A::NAME) })
    }
}

struct Collected<A: BulkCollectionAction<R>, R: ModelResource> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, R)>,
}

impl<A: BulkCollectionAction<R>, R: ModelResource> BulkRunner<R> for Collected<A, R> {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user, record))
    }

    fn modal_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(modal_for(self.form.as_ref(), user))
    }

    fn prepare<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, Box<dyn Any + Send + Sync>> {
        prepare(self.form.as_ref(), user, input, relationships)
    }

    fn handles_all(&self) -> bool {
        true
    }

    fn run<'a>(
        &'a self,
        _user: &'a R::User,
        _record: &'a mut R::Model,
        _input: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, ()> {
        Box::pin(async { wrong_kind(A::NAME) })
    }

    fn run_all<'a>(
        &'a self,
        user: &'a R::User,
        records: &'a mut [R::Model],
        input: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(A::handle(records, user, typed(input)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outcome_groups_the_reasons_that_skipped_and_failed_records() {
        let mut outcome = BulkOutcome::new(6);
        outcome.record(Ok(true));
        outcome.record(Ok(false));
        outcome.record(Err(Skip("not ready".into()).into()));
        outcome.record(Err(Skip("not ready".into()).into()));
        outcome.record(Err(Fail("refused by the mail server".into()).into()));
        outcome.record(Err(laravel::Error::msg("connection reset")));
        assert_eq!((outcome.succeeded, outcome.failed, outcome.unprocessed()), (1, 2, 5));
        assert_eq!(
            outcome.reasons,
            [
                BulkReason {
                    failed: false,
                    reason: "not ready".into(),
                    count: 2
                },
                BulkReason {
                    failed: true,
                    reason: "refused by the mail server".into(),
                    count: 1
                },
            ]
        );
    }

    #[test]
    fn a_rolled_back_run_fails_every_record_it_ran_on() {
        let mut outcome = BulkOutcome::new(5);
        outcome.record(Ok(true));
        outcome.record(Ok(true));
        outcome.record(Err(Skip("not ready".into()).into()));
        outcome.roll_back(3, &Fail("the feed is down".into()).into());
        assert_eq!((outcome.succeeded, outcome.failed), (0, 3));
        assert_eq!(outcome.reasons.len(), 2);
        assert_eq!(outcome.reasons[1].reason, "the feed is down");
        assert_eq!(outcome.reasons[1].count, 3);

        let mut unexplained = BulkOutcome::new(2);
        unexplained.roll_back(2, &laravel::Error::msg("a deadlock"));
        assert_eq!((unexplained.failed, unexplained.reasons.len()), (2, 0));
    }
}
