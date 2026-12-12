//! The actions that [`Panel::resources_with`](crate::Panel::resources_with) adds to every resource of
//! a panel, such as a plugin's "Translate" or "Pin": typed by the panel's user rather than by one
//! resource, each over the [`ResourceIdentity`] of the resource it runs on, under that resource's
//! policy.

use std::any::type_name;
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use serde_json::{Map, Value};

use super::builtin::assert_not_builtin;
use super::bulk::Titles;
use super::run::{assert_no_uploads, modal_for, validate};
use super::{ActionDefinition, ActionName, ActionResult, BulkOutcome, Input, RecordLessAction, Relationships};
use crate::form::Form;
use crate::resource::{BoxFuture, RecordAbility, ResourceAbility, ResourceIdentity};
use crate::schema;

/// An action in the list's header of every resource that it is added to, which runs on no record,
/// such as a plugin's "Sync translations":
///
/// ```ignore
/// #[derive(Action)]
/// pub struct SyncTranslations;
///
/// impl PanelResourceAction<User> for SyncTranslations {
///     type Input = ();
///
///     fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
///         definition.icon(Icon::Languages)
///     }
///
///     async fn handle(user: &User, resource: &dyn ResourceIdentity<User>, _input: ()) -> laravel::Result<ActionResult> {
///         Translations::sync(resource.slug()).await?;
///         Ok(ActionResult::success("Synced."))
///     }
/// }
/// ```
///
/// Each resource's policy decides who sees and runs it, through [`ABILITY`](Self::ABILITY), and
/// [`authorize`](Self::authorize) may deny more.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action that a panel adds to its resources' headers for `{U}`",
    label = "no `impl halogen::action::PanelResourceAction<{U}>` for this type",
    note = "implement `halogen::action::PanelResourceAction<{U}>` for `{Self}`, and add it in \
            `Panel::resources_with` with `add_header_action`"
)]
pub trait PanelResourceAction<U>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives: `()` for no modal, or a struct
    /// that derives `halogen::Input`.
    type Input: Input;

    /// The ability of each resource's policy that a user needs to see and run the action:
    /// `view_any`, that of the list, by default.
    const ABILITY: ResourceAbility = ResourceAbility::ViewAny;

    /// How the action shows, built on `definition`. Its `visible` and `disabled` closures receive `&()`.
    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input>;

    /// Whether `user`, whom the policy allows, may run the action on `resource`. Every such user may
    /// by default.
    fn authorize(user: &U, resource: &dyn ResourceIdentity<U>) -> impl Future<Output = laravel::Result<Access>> + Send {
        let _ = (user, resource);
        async { Ok(Access::allow()) }
    }

    /// Runs the action on `resource`, with the modal's validated `input`. No record is locked for
    /// it, so it opens a transaction of its own when its writes need one.
    fn handle(
        user: &U,
        resource: &dyn ResourceIdentity<U>,
        input: Self::Input,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// An action on each row of the lists of the resources that it is added to, such as a plugin's
/// "Pin", which runs on the record by its route key. Each resource's policy decides on which records
/// a user sees and runs it, through [`ABILITY`](Self::ABILITY).
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action that a panel adds to its resources' records for `{U}`",
    label = "no `impl halogen::action::PanelRecordAction<{U}>` for this type",
    note = "implement `halogen::action::PanelRecordAction<{U}>` for `{Self}`, and add it in \
            `Panel::resources_with` with `add_record_action`"
)]
pub trait PanelRecordAction<U>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives.
    type Input: Input;

    /// The ability of the resource's policy over the record that a user needs to see and run the
    /// action: `view`, `update` or `delete`, `update` by default.
    const ABILITY: RecordAbility = RecordAbility::Update;

    /// How the action shows, built on `definition`. Its `visible` and `disabled` closures receive `&()`.
    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input>;

    /// Runs the action on the record of `resource` whose route key is `key`, with the modal's
    /// validated `input`. With the panel's `database_transactions` on, it runs in a transaction that
    /// holds the record locked from the policy's check to its end.
    fn handle(
        user: &U,
        resource: &dyn ResourceIdentity<U>,
        key: &str,
        input: Self::Input,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// An action on the selected rows of the lists of the resources that it is added to, which runs
/// on each record that the resource's policy allows it on, through [`ABILITY`](Self::ABILITY).
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a bulk action that a panel adds to its resources for `{U}`",
    label = "no `impl halogen::action::PanelBulkAction<{U}>` for this type",
    note = "implement `halogen::action::PanelBulkAction<{U}>` for `{Self}`, and add it in \
            `Panel::resources_with` with `add_bulk_action`"
)]
pub trait PanelBulkAction<U>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives for each record.
    type Input: Input + Sync;

    /// The ability of the resource's policy over a record that the action needs to run on it:
    /// `view`, `update` or `delete`, `update` by default.
    const ABILITY: RecordAbility = RecordAbility::Update;

    /// How the action shows, built on `definition`. Its `visible` and `disabled` closures receive `&()`.
    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input>;

    /// Runs the action on the record of `resource` whose route key is `key`: `Ok(true)` once it ran on
    /// it, `Ok(false)` when the record doesn't allow it, and a [`Skip`](super::Skip) or a
    /// [`Fail`](super::Fail) with its reason, as a resource's own bulk action answers. Each record
    /// gets a transaction of its own, as a record action's run does, and an
    /// [`atomic`](ActionDefinition::atomic) action's records share one, which a failure rolls back.
    fn handle(
        user: &U,
        resource: &dyn ResourceIdentity<U>,
        key: &str,
        input: &Self::Input,
    ) -> impl Future<Output = laravel::Result<bool>> + Send;
}

/// Where an added action shows, and the ability of the resource's policy that it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placement {
    /// The list's header.
    Header(ResourceAbility),
    /// Each row.
    Record(RecordAbility),
    /// The header of the record's edit and View pages.
    RecordHeader(RecordAbility),
    /// The table's toolbar, over the selected rows.
    Bulk(RecordAbility),
}

/// A bulk action whose input is validated, which runs on each selected record that the resource's
/// policy allows it on.
pub(crate) trait PreparedBulk<U>: Send + Sync {
    /// Runs the action on the record of `resource` whose route key is `key`.
    fn handle<'a>(&'a self, user: &'a U, resource: &'a dyn ResourceIdentity<U>, key: &'a str) -> BoxFuture<'a, bool>;
}

/// An action that [`Panel::resources_with`](crate::Panel::resources_with) adds to a resource, its type
/// erased: what it shows as, where, and its typed run.
pub(crate) struct AddedAction<U> {
    pub(crate) action: RecordLessAction<U>,
    pub(crate) placement: Placement,
    /// Whether a bulk action runs on every selected record or on none.
    atomic: bool,
    /// A bulk action's toast titles.
    titles: Titles,
    runner: Box<dyn AddedRunner<U>>,
}

impl<U> std::fmt::Debug for AddedAction<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddedAction")
            .field("placement", &self.placement)
            .finish_non_exhaustive()
    }
}

impl<U: Send + Sync + 'static> AddedAction<U> {
    /// The header action `A`.
    pub(crate) fn header<A: PanelResourceAction<U>>() -> Self {
        let definition = A::definition(ActionDefinition::new());
        assert_not_bulk(A::NAME, &definition);
        let (mut action, form) = defined::<A, U, A::Input>(A::NAME, definition);
        action.schema.is_resource_action = true;
        Self {
            action,
            placement: Placement::Header(A::ABILITY),
            atomic: false,
            titles: Titles::default(),
            runner: Box::new(Header::<A, U> {
                form,
                action: PhantomData,
            }),
        }
    }

    /// The record action `A`.
    pub(crate) fn record<A: PanelRecordAction<U>>() -> Self {
        let definition = A::definition(ActionDefinition::new());
        assert_not_bulk(A::NAME, &definition);
        let (action, form) = defined::<A, U, A::Input>(A::NAME, definition);
        Self {
            action,
            placement: Placement::Record(A::ABILITY),
            atomic: false,
            titles: Titles::default(),
            runner: Box::new(Record::<A, U> {
                form,
                action: PhantomData,
            }),
        }
    }

    /// The record action `A` in the header of the record's edit and View pages.
    pub(crate) fn record_header<A: PanelRecordAction<U>>() -> Self {
        Self {
            placement: Placement::RecordHeader(A::ABILITY),
            ..Self::record::<A>()
        }
    }

    /// The bulk action `A`.
    pub(crate) fn bulk<A: PanelBulkAction<U>>() -> Self {
        let definition = A::definition(ActionDefinition::new());
        let (atomic, titles) = (definition.atomic, definition.titles.clone());
        let (action, form) = defined::<A, U, A::Input>(A::NAME, definition);
        Self {
            action,
            placement: Placement::Bulk(A::ABILITY),
            atomic,
            titles,
            runner: Box::new(Bulk::<A, U> {
                form,
                action: PhantomData,
            }),
        }
    }

    /// The action's wire name.
    pub(crate) fn name(&self) -> &str {
        self.action.name()
    }

    /// The action's schema, its label in the request's locale.
    pub(crate) fn localized_schema(&self) -> schema::Action {
        self.action.localized_schema()
    }

    /// The action's schema, its label in the request's locale and its modal as `user` may see it.
    pub(crate) async fn schema_for(&self, user: &U) -> laravel::Result<schema::Action> {
        let mut schema = self.action.localized_schema();
        schema.schema = self.runner.modal_for(user).await?;
        Ok(schema)
    }

    /// What the action is for a user whom the policy allows or denies it with `access`, as the page
    /// receives it: `None` when the page hides it.
    pub(crate) fn page_state(&self, access: Access) -> Option<schema::RecordActionState> {
        super::record_less::page_state_of(self.action.state_with(access))
    }

    /// Checks that the page offers the action to a user whom the policy allows or denies it with
    /// `access`: a `403` otherwise.
    pub(crate) fn authorize(&self, access: Access) -> laravel::Result<()> {
        self.action.authorize_with(access)
    }

    /// Refuses a run of an action that
    /// [requires a password confirmation](ActionDefinition::requires_password_confirmation) by a user
    /// who hasn't given one recently, with a `423`, as a resource's own action's run does: a record
    /// action names its resource's slug and the record's route key in `record`.
    pub(crate) async fn require_confirmation(&self, record: Option<(&str, &str)>) -> laravel::Result<()> {
        crate::auth::confirmation::require::<U>(&self.action.schema, record).await
    }

    /// Whether the bulk action runs on every selected record or on none
    /// ([`ActionDefinition::atomic`]).
    pub(crate) fn is_atomic(&self) -> bool {
        self.atomic
    }

    /// The outcome of the bulk action's run on the selected route keys `keys`, before it runs on any,
    /// with its toast's titles.
    pub(crate) fn outcome(&self, keys: &[String]) -> BulkOutcome {
        let mut outcome = BulkOutcome::new(keys);
        outcome.titles = self.titles.clone();
        outcome
    }

    /// Whether the action's own `authorize` lets `user` run it on `resource`, for a header action.
    pub(crate) fn allows<'a>(&'a self, user: &'a U, resource: &'a dyn ResourceIdentity<U>) -> BoxFuture<'a, Access> {
        self.runner.authorize(user, resource)
    }

    /// Validates `input` and runs the action on `resource`, on the record `key` for a record action.
    pub(crate) fn run<'a>(
        &'a self,
        user: &'a U,
        resource: &'a dyn ResourceIdentity<U>,
        key: Option<&'a str>,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, U>,
    ) -> BoxFuture<'a, ActionResult> {
        self.runner.run(user, resource, key, input, relationships)
    }

    /// Validates `input` for the bulk action, which then runs on each selected record.
    pub(crate) fn prepare_bulk<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, U>,
    ) -> BoxFuture<'a, Box<dyn PreparedBulk<U> + 'a>> {
        self.runner.prepare_bulk(user, input, relationships)
    }
}

/// The action `A` named `name` as `definition` shows it, and its modal, which takes no uploads,
/// since it runs where the resource's own uploads don't reach.
fn defined<A: 'static, U: Send + Sync + 'static, I: Input>(
    name: &str,
    definition: ActionDefinition<(), I>,
) -> (RecordLessAction<U>, Option<Form<I>>) {
    assert_not_builtin::<A>(name);
    assert!(
        definition.rate_limit.is_none(),
        "the action `{name}` that `Panel::resources_with` adds can't take a rate limit: its runs count under no resource of its own",
    );
    assert!(
        definition.count_badge.is_none(),
        "the action `{name}` that `Panel::resources_with` adds can't read its badge per request with \
         `count_badge_with`: only a resource's or a page's own action on no record does",
    );
    let (action, form) = RecordLessAction::defined(name, type_name::<A>(), definition);
    assert_no_uploads(name, form.as_ref(), "the actions that `Panel::resources_with` adds");
    (action, form)
}

/// Refuses what only a bulk action has, for the header or record action named `name`.
fn assert_not_bulk<I>(name: &str, definition: &ActionDefinition<(), I>) {
    assert!(
        !definition.atomic && definition.titles.is_empty(),
        "the action `{name}` that `Panel::resources_with` adds runs on one record or on none: only a bulk action is \
         atomic or has its toast's titles",
    );
}

/// The typed half of an [`AddedAction`]: its modal and its run.
trait AddedRunner<U>: Send + Sync {
    fn modal_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Option<Vec<schema::Component>>>;

    fn authorize<'a>(&'a self, user: &'a U, resource: &'a dyn ResourceIdentity<U>) -> BoxFuture<'a, Access> {
        let _ = (user, resource);
        Box::pin(async { Ok(Access::allow()) })
    }

    fn run<'a>(
        &'a self,
        user: &'a U,
        resource: &'a dyn ResourceIdentity<U>,
        key: Option<&'a str>,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, U>,
    ) -> BoxFuture<'a, ActionResult> {
        let _ = (user, resource, key, input, relationships);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    fn prepare_bulk<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, U>,
    ) -> BoxFuture<'a, Box<dyn PreparedBulk<U> + 'a>> {
        let _ = (user, input, relationships);
        Box::pin(async { Err(laravel::abort(404)) })
    }
}

struct Header<A: PanelResourceAction<U>, U> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, U)>,
}

impl<A: PanelResourceAction<U>, U: Send + Sync + 'static> AddedRunner<U> for Header<A, U> {
    fn modal_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(modal_for(self.form.as_ref(), user))
    }

    fn authorize<'a>(&'a self, user: &'a U, resource: &'a dyn ResourceIdentity<U>) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user, resource))
    }

    fn run<'a>(
        &'a self,
        user: &'a U,
        resource: &'a dyn ResourceIdentity<U>,
        key: Option<&'a str>,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, U>,
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            if key.is_some() {
                return Err(laravel::abort(404));
            }
            let input = validate(self.form.as_ref(), user, input, relationships).await?;
            A::handle(user, resource, input).await
        })
    }
}

struct Record<A: PanelRecordAction<U>, U> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, U)>,
}

impl<A: PanelRecordAction<U>, U: Send + Sync + 'static> AddedRunner<U> for Record<A, U> {
    fn modal_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(modal_for(self.form.as_ref(), user))
    }

    fn run<'a>(
        &'a self,
        user: &'a U,
        resource: &'a dyn ResourceIdentity<U>,
        key: Option<&'a str>,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, U>,
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            let key = key.ok_or_else(|| laravel::abort(404))?;
            let input = validate(self.form.as_ref(), user, input, relationships).await?;
            A::handle(user, resource, key, input).await
        })
    }
}

struct Bulk<A: PanelBulkAction<U>, U> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, U)>,
}

impl<A: PanelBulkAction<U>, U: Send + Sync + 'static> AddedRunner<U> for Bulk<A, U> {
    fn modal_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(modal_for(self.form.as_ref(), user))
    }

    fn prepare_bulk<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, U>,
    ) -> BoxFuture<'a, Box<dyn PreparedBulk<U> + 'a>> {
        Box::pin(async move {
            let input = validate(self.form.as_ref(), user, input, relationships).await?;
            let prepared: Box<dyn PreparedBulk<U> + 'a> = Box::new(Validated::<A, U> {
                input,
                action: PhantomData,
            });
            Ok(prepared)
        })
    }
}

/// The validated input of the bulk action `A`.
struct Validated<A: PanelBulkAction<U>, U> {
    input: A::Input,
    action: PhantomData<fn() -> (A, U)>,
}

impl<A: PanelBulkAction<U>, U: Send + Sync + 'static> PreparedBulk<U> for Validated<A, U> {
    fn handle<'a>(&'a self, user: &'a U, resource: &'a dyn ResourceIdentity<U>, key: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(A::handle(user, resource, key, &self.input))
    }
}
