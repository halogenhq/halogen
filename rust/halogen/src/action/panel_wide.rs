use std::any::{TypeId, type_name};
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use serde_json::{Map, Value};

use super::builtin::assert_not_builtin;
use super::bulk::Titles;
use super::definition::ActionSpec;
use super::result::Answers;
use super::run::{RunInput, assert_no_uploads, modal_for, validated};
use super::{ActionDefinition, ActionName, ActionResult, BulkOutcome, Input, RecordLessAction};
use crate::PolicyAbility;
use crate::form::FormSpec;
use crate::http::precognition::Precognition;
use crate::macro_support::hooked;
use crate::panel::{AbilityList, Decider};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placement {
    Header(ResourceAbility),
    Record(RecordAbility),
    RecordHeader(RecordAbility),
    Bulk(RecordAbility),
}

pub(crate) trait PreparedBulk<U>: Send + Sync {
    fn handle<'a>(&'a self, user: &'a U, resource: &'a dyn ResourceIdentity<U>, key: &'a str) -> BoxFuture<'a, bool>;
}

pub(crate) struct AddedAction<U> {
    pub(crate) action: RecordLessAction<U>,
    pub(crate) placement: Placement,
    atomic: bool,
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
    #[track_caller]
    pub(crate) fn header<A: PanelResourceAction<U>>() -> Self {
        let definition = A::definition(ActionDefinition::new()).spec;
        assert_not_bulk(A::NAME, &definition);
        assert!(
            !definition.queued,
            "the panel's header action `{}` runs during the request: only a resource's or a page's own action runs on \
             the queue",
            A::NAME,
        );
        definition.assert_no_transaction_to_leave(A::NAME);
        let mut action = defined::<A, U>(A::NAME, definition);
        action.schema.resource_action = true;
        Self {
            action,
            placement: Placement::Header(A::ABILITY),
            atomic: false,
            titles: Titles::default(),
            runner: Box::new(Header::<A, U>(PhantomData)),
        }
    }

    #[track_caller]
    pub(crate) fn record<A: PanelRecordAction<U>>() -> Self {
        let definition = A::definition(ActionDefinition::new()).spec;
        assert_not_bulk(A::NAME, &definition);
        let action = defined::<A, U>(A::NAME, definition);
        Self {
            action,
            placement: Placement::Record(A::ABILITY),
            atomic: false,
            titles: Titles::default(),
            runner: Box::new(Record::<A, U>(PhantomData)),
        }
    }

    #[track_caller]
    pub(crate) fn record_header<A: PanelRecordAction<U>>() -> Self {
        Self {
            placement: Placement::RecordHeader(A::ABILITY),
            ..Self::record::<A>()
        }
    }

    #[track_caller]
    pub(crate) fn bulk<A: PanelBulkAction<U>>() -> Self {
        let mut definition = A::definition(ActionDefinition::new()).spec;
        let (atomic, titles) = (definition.atomic, std::mem::take(&mut definition.titles));
        let action = defined::<A, U>(A::NAME, definition);
        Self {
            action,
            placement: Placement::Bulk(A::ABILITY),
            atomic,
            titles,
            runner: Box::new(Bulk::<A, U>(PhantomData)),
        }
    }

    pub(crate) fn name(&self) -> &str {
        self.action.name()
    }

    pub(crate) fn localized_schema(&self) -> schema::Action {
        self.action.localized_schema()
    }

    pub(crate) async fn schema_for(&self, user: &U) -> laravel::Result<schema::Action> {
        let mut schema = self.action.localized_schema();
        schema.schema = modal_for(self.action.form(), user).await?;
        Ok(schema)
    }

    pub(crate) fn page_state(&self, access: Access) -> Option<schema::RecordActionState> {
        super::record_less::page_state_of(self.action.state_with(access))
    }

    pub(crate) fn authorize(&self, access: Access) -> laravel::Result<()> {
        self.action.authorize_with(access)
    }

    pub(crate) fn form(&self) -> laravel::Result<&FormSpec> {
        self.action.form().ok_or_else(|| laravel::abort(404))
    }

    pub(crate) fn modal_form(&self) -> Option<(&str, &FormSpec)> {
        Some((self.name(), self.action.form()?))
    }

    pub(crate) async fn require_confirmation(
        &self,
        record: Option<(&str, &str)>,
        check: Option<&Precognition>,
    ) -> laravel::Result<()> {
        crate::accounts::confirmation::require::<U>(&self.action.schema, record, check).await
    }

    pub(crate) fn is_atomic(&self) -> bool {
        self.atomic
    }

    pub(crate) fn outcome(&self, keys: &[String]) -> BulkOutcome {
        let mut outcome = BulkOutcome::new(keys);
        outcome.titles = self.titles.clone();
        outcome
    }

    pub(crate) fn allows<'a>(&'a self, user: &'a U, resource: &'a dyn ResourceIdentity<U>) -> BoxFuture<'a, Access> {
        self.runner.authorize(user, resource)
    }

    // Its own `authorize` on `resource`, and its modal's abilities.
    pub(crate) fn list_abilities<'p>(&'p self, resource: &'p dyn ResourceIdentity<U>, list: &mut AbilityList<'p, U>) {
        list.user(
            self.runner.ability(),
            self.runner.action_type().map(Decider::Type),
            move |user| Box::pin(async move { Ok(self.runner.authorize(user, resource).await?.allowed()) }),
        );
        if let Some(form) = self.action.form() {
            form.list_abilities(list);
        }
    }

    pub(crate) async fn run(
        &self,
        user: &U,
        resource: &dyn ResourceIdentity<U>,
        key: Option<&str>,
        input: RunInput,
    ) -> laravel::Result<ActionResult> {
        let runs_on_a_record = match self.placement {
            Placement::Header(_) => false,
            Placement::Record(_) | Placement::RecordHeader(_) => true,
            Placement::Bulk(_) => return Err(laravel::abort(404)),
        };
        if runs_on_a_record != key.is_some() {
            return Err(laravel::abort(404));
        }
        let values = validated(self.action.form(), user, input).await?;
        let result = self
            .runner
            .run(user, resource, key.unwrap_or_default(), values)?
            .await?;
        result.declared(Answers::default())
    }

    pub(crate) async fn prepare_bulk(&self, user: &U, input: RunInput) -> laravel::Result<Box<dyn PreparedBulk<U>>> {
        if !matches!(self.placement, Placement::Bulk(_)) {
            return Err(laravel::abort(404));
        }
        self.runner
            .prepare_bulk(validated(self.action.form(), user, input).await?)
    }
}

// It takes no uploads, since it runs where the resource's own uploads don't reach.
#[track_caller]
fn defined<A: 'static, U: Send + Sync + 'static>(name: &str, definition: ActionSpec) -> RecordLessAction<U> {
    assert_not_builtin(TypeId::of::<A>(), name);
    assert!(
        definition.rate_limit.is_none(),
        "the action `{name}` that `Panel::resources_with` adds can't take a rate limit: its runs count under no resource of its own",
    );
    assert!(
        definition.count_badge.is_none(),
        "the action `{name}` that `Panel::resources_with` adds can't read its badge per request with \
         `count_badge_with`: only a resource's or a page's own action on no record does",
    );
    assert!(
        !definition.downloads && !definition.reveals,
        "the action `{name}` that `Panel::resources_with` adds can't download a file or reveal values: only a \
         resource's or a page's own action does",
    );
    let action = RecordLessAction::defined(name, type_name::<A>(), definition);
    assert_no_uploads(name, action.form(), "the actions that `Panel::resources_with` adds");
    action
}

#[track_caller]
fn assert_not_bulk(name: &str, definition: &ActionSpec) {
    assert!(
        !definition.atomic && definition.titles.is_empty(),
        "the action `{name}` that `Panel::resources_with` adds runs on one record or on none: only a bulk action is \
         atomic or has its toast's titles",
    );
}

// What an added action's type does, each of these where its placement calls it.
trait AddedRunner<U>: Send + Sync {
    // The action's own `authorize`, which `authorize` asks the panel's hooks about first: none for one that its
    // placement's policy method decides alone.
    fn ability(&self) -> Option<PolicyAbility> {
        None
    }

    fn action_type(&self) -> Option<TypeId> {
        None
    }

    fn authorize<'a>(&'a self, user: &'a U, resource: &'a dyn ResourceIdentity<U>) -> BoxFuture<'a, Access> {
        let _ = (user, resource);
        Box::pin(async { Ok(Access::allow()) })
    }

    fn run<'a>(
        &'a self,
        user: &'a U,
        resource: &'a dyn ResourceIdentity<U>,
        key: &'a str,
        values: Map<String, Value>,
    ) -> laravel::Result<BoxFuture<'a, ActionResult>> {
        let _ = (user, resource, key, values);
        Err(laravel::abort(404))
    }

    fn prepare_bulk(&self, values: Map<String, Value>) -> laravel::Result<Box<dyn PreparedBulk<U>>> {
        let _ = values;
        Err(laravel::abort(404))
    }
}

struct Header<A, U>(PhantomData<fn() -> (A, U)>);

impl<A: PanelResourceAction<U>, U: Send + Sync + 'static> AddedRunner<U> for Header<A, U> {
    fn ability(&self) -> Option<PolicyAbility> {
        PolicyAbility::authorize(A::OWNER, false)
    }

    fn action_type(&self) -> Option<TypeId> {
        Some(TypeId::of::<A>())
    }

    fn authorize<'a>(&'a self, user: &'a U, resource: &'a dyn ResourceIdentity<U>) -> BoxFuture<'a, Access> {
        hooked(self.ability(), Some(user), Box::pin(A::authorize(user, resource)))
    }

    fn run<'a>(
        &'a self,
        user: &'a U,
        resource: &'a dyn ResourceIdentity<U>,
        _key: &'a str,
        values: Map<String, Value>,
    ) -> laravel::Result<BoxFuture<'a, ActionResult>> {
        Ok(Box::pin(A::handle(user, resource, A::Input::decode(values)?)))
    }
}

struct Record<A, U>(PhantomData<fn() -> (A, U)>);

impl<A: PanelRecordAction<U>, U: Send + Sync + 'static> AddedRunner<U> for Record<A, U> {
    fn run<'a>(
        &'a self,
        user: &'a U,
        resource: &'a dyn ResourceIdentity<U>,
        key: &'a str,
        values: Map<String, Value>,
    ) -> laravel::Result<BoxFuture<'a, ActionResult>> {
        Ok(Box::pin(A::handle(user, resource, key, A::Input::decode(values)?)))
    }
}

struct Bulk<A, U>(PhantomData<fn() -> (A, U)>);

impl<A: PanelBulkAction<U>, U: Send + Sync + 'static> AddedRunner<U> for Bulk<A, U> {
    fn prepare_bulk(&self, values: Map<String, Value>) -> laravel::Result<Box<dyn PreparedBulk<U>>> {
        Ok(Box::new(Validated::<A, U> {
            input: A::Input::decode(values)?,
            action: PhantomData,
        }))
    }
}

struct Validated<A: PanelBulkAction<U>, U> {
    input: A::Input,
    action: PhantomData<fn() -> (A, U)>,
}

impl<A: PanelBulkAction<U>, U: Send + Sync + 'static> PreparedBulk<U> for Validated<A, U> {
    fn handle<'a>(&'a self, user: &'a U, resource: &'a dyn ResourceIdentity<U>, key: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(A::handle(user, resource, key, &self.input))
    }
}
