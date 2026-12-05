use std::any::Any;
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use laravel::rate_limit::Limit;
use serde_json::{Map, Value};

use super::builtin::assert_not_builtin;
use super::definition::RecordFn;
use super::record_less::{RecordLessAction, ResourceAction};
use super::trigger::{Trigger, trigger_methods};
use super::{
    ActionDefinition, ActionName, Input, Relationships, assert_new, check_modal, find_record_less, modal_for,
    record_less_states, throttle, validate,
};
use crate::form::Form;
use crate::http::PanelUser;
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

/// How a run of a bulk action went: of the `total` selected records, how many it ran on and how many
/// failed. The others were skipped.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BulkOutcome {
    /// How many records were selected.
    pub total: u64,
    /// How many records the action ran on.
    pub succeeded: u64,
    /// How many records the action failed on.
    pub failed: u64,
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
    /// out of the user's reach, or the action doesn't allow them, and those it failed on.
    pub fn unprocessed(&self) -> u64 {
        self.total - self.succeeded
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
                    let mut schema = group.to_schema();
                    for (action, action_schema) in group.actions.iter().zip(&mut schema.group) {
                        *action_schema = action.schema_for(user).await?;
                    }
                    schema::ActionItem::Group(schema)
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

    fn to_schema(&self) -> schema::ActionGroup {
        schema::ActionGroup {
            group: self.actions.iter().map(|action| action.schema.clone()).collect(),
            label: self.trigger.label.as_ref().map(crate::i18n::Label::text),
            icon: self.trigger.icon,
            color: self.trigger.color,
            view: self.trigger.view,
            tooltip: self.trigger.tooltip.clone(),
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

/// A bulk action that [`BulkActions::add`] registered, with its type erased.
pub struct BulkRecordAction<R: ModelResource> {
    schema: schema::Action,
    visible: Option<Box<RecordFn<R::Model>>>,
    disabled: Option<Box<RecordFn<R::Model>>>,
    rate_limit: Option<Limit>,
    runner: Box<dyn BulkRunner<R>>,
}

impl<R: ModelResource> BulkRecordAction<R> {
    fn new<A: BulkAction<R>>() -> Self {
        assert_not_builtin::<A>(A::NAME);
        let definition = A::definition(ActionDefinition::new());
        check_modal(A::NAME, definition.form.as_ref());
        Self {
            schema: definition.to_schema(A::NAME),
            visible: definition.visible,
            disabled: definition.disabled,
            rate_limit: definition.rate_limit,
            runner: Box::new(Typed::<A, R> {
                form: definition.form,
                action: PhantomData,
            }),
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
        throttle(self.rate_limit, user, &format!("{slug}|{}", self.name())).await
    }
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

    /// Whether `user` may run the action on `record`.
    pub async fn allows(&self, user: &R::User, record: &R::Model) -> laravel::Result<bool> {
        self.action.allows(user, record).await
    }

    /// Runs the action on `record`, which [`allows`](Self::allows) it.
    pub async fn run(&self, user: &R::User, record: &mut R::Model) -> laravel::Result<()> {
        self.action.runner.run(user, record, &*self.input).await
    }
}

/// The typed half of a [`BulkRecordAction`].
trait BulkRunner<R: ModelResource>: Send + Sync {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access>;

    fn modal_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Option<Vec<schema::Component>>>;

    fn prepare<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, Box<dyn Any + Send + Sync>>;

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, ()>;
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
        Box::pin(async move {
            let input: A::Input = validate(self.form.as_ref(), user, input, relationships).await?;
            Ok(Box::new(input) as Box<dyn Any + Send + Sync>)
        })
    }

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: &'a (dyn Any + Send + Sync),
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let input = input
                .downcast_ref::<A::Input>()
                .expect("a run's input is its action's, which `prepare` decoded");
            A::handle(record, user, input).await
        })
    }
}
