use std::any::TypeId;
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use schemars::Schema;
use serde_json::{Map, Value};

use super::definition::{self, Words};
use super::record_less::Runner;
use super::run::{assert_no_uploads, check_modal, modal_for, throttle, validated};
use super::{ActionDefinition, ActionName, ActionResult, Input, RateLimit, Relationships, assert_not_builtin};
use crate::PanelUser;
use crate::form::FormSpec;
use crate::resource::{BoxFuture, ErasedRecord, RecordFn};
use crate::schema;

/// An action of the user menu, which runs for the logged-in user, on no record, such as clearing their
/// drafts, as Filament's user menu actions do. `authorize` decides whether the user sees it, and
/// `handle` runs it, with the input that its modal collects; an action without a modal or a
/// confirmation runs as soon as it is picked.
///
/// ```ignore
/// #[derive(Action)]
/// pub struct ClearMyDrafts;
///
/// impl UserMenuAction<User> for ClearMyDrafts {
///     type Input = ();
///
///     fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
///         definition.icon(Icon::Trash2).color(Color::Danger).requires_confirmation()
///     }
///
///     async fn authorize(user: &User) -> laravel::Result<Access> {
///         Ok(Access::allow())
///     }
///
///     async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
///         Ok(ActionResult::none())
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).user_menu_items([MenuItem::action::<ClearMyDrafts>()])
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action of the user menu of `{U}`",
    label = "no `impl halogen::action::UserMenuAction<{U}>` for this type",
    note = "implement `halogen::action::UserMenuAction<{U}>` for `{Self}`, and add it with `MenuItem::action`"
)]
pub trait UserMenuAction<U: PanelUser>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives: `()` for no modal, or a struct
    /// that derives `halogen::Input`.
    type Input: Input;

    /// How the action shows, built on `definition`. Its `visible` and `disabled` closures receive `&()`.
    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input>;

    /// Whether `user` may run the action. A user it denies doesn't see it, and a request that runs it
    /// anyway gets a `403` with the denial's message.
    fn authorize(user: &U) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action for `user`, with the modal's validated `input`.
    fn handle(user: &U, input: Self::Input) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

pub(crate) struct MenuAction<U> {
    schema: schema::Action,
    words: Words,
    visible: Option<RecordFn<bool>>,
    disabled: Option<RecordFn<bool>>,
    rate_limit: Option<RateLimit>,
    form: Option<FormSpec>,
    runner: Box<dyn Runner<U>>,
}

impl<U: PanelUser> MenuAction<U> {
    pub(crate) fn new<A: UserMenuAction<U>>() -> Self {
        assert_not_builtin(TypeId::of::<A>(), A::NAME);
        let definition = A::definition(ActionDefinition::new()).spec;
        check_modal(A::NAME, definition.form.as_ref());
        assert_no_uploads(A::NAME, definition.form.as_ref(), "the user menu's actions");
        if let Some(field) = definition
            .form
            .iter()
            .flat_map(FormSpec::fields)
            .find(|field| field.relationship().is_some())
        {
            panic!(
                "the action `{}` can't show the relationship select `{}`: the user menu has no resource of its records",
                A::NAME,
                field.name(),
            );
        }
        assert!(
            !definition.requires_version,
            "the action `{}` runs on no record, so it has no record's version to require",
            A::NAME,
        );
        assert!(
            !definition.undoable,
            "the action `{}` runs on no record, so it changes no record's values to undo",
            A::NAME,
        );
        assert!(
            definition.optimistic.is_none(),
            "the action `{}` runs on no record, so it has no row to show its outcome in at once",
            A::NAME,
        );
        assert!(
            !definition.queued,
            "the action `{}` runs on no record: only a record or bulk action runs on the queue",
            A::NAME,
        );
        Self {
            schema: definition.to_schema(A::NAME),
            words: definition.words(),
            visible: definition.visible,
            disabled: definition.disabled,
            rate_limit: definition.rate_limit,
            form: definition.form,
            runner: Box::new(Typed::<A, U>(PhantomData)),
        }
    }

    pub(crate) fn name(&self) -> &str {
        &self.schema.name
    }

    pub(crate) async fn to_schema_for(&self, user: &U) -> laravel::Result<Option<schema::Action>> {
        if !self.is_visible() || !self.runner.authorize(user).await?.allowed() {
            return Ok(None);
        }
        let mut action = definition::localized(self.schema.clone(), &self.words);
        action.schema = modal_for(self.form.as_ref(), user).await?;
        Ok(Some(action))
    }

    pub(crate) fn requires_password_confirmation(mut self) -> Self {
        self.schema.requires_password_confirmation = true;
        self
    }

    async fn authorize(&self, user: &U) -> laravel::Result<()> {
        if !self.is_visible()
            || self
                .disabled
                .as_ref()
                .is_some_and(|disabled| disabled.call(&ErasedRecord::none()))
        {
            return Err(laravel::abort(403));
        }
        self.runner.authorize(user).await?.authorize()
    }

    pub(crate) async fn form_for(&self, user: &U) -> laravel::Result<&FormSpec> {
        self.authorize(user).await?;
        self.form.as_ref().ok_or_else(|| laravel::abort(404))
    }

    pub(crate) async fn run(&self, user: &U, input: Map<String, Value>) -> laravel::Result<ActionResult> {
        self.authorize(user).await?;
        crate::auth::confirmation::require::<U>(&self.schema, None).await?;
        throttle(self.rate_limit.as_ref(), user, &format!("user-menu|{}", self.name())).await?;
        let values = validated(self.form.as_ref(), user, input, &Relationships::none()).await?;
        self.runner.run(user, values)?.await
    }

    fn is_visible(&self) -> bool {
        self.visible
            .as_ref()
            .is_none_or(|visible| visible.call(&ErasedRecord::none()))
    }
}

struct Typed<A, U>(PhantomData<fn() -> (A, U)>);

impl<A: UserMenuAction<U>, U: PanelUser> Runner<U> for Typed<A, U> {
    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user))
    }

    fn run<'a>(&'a self, user: &'a U, values: Map<String, Value>) -> laravel::Result<BoxFuture<'a, ActionResult>> {
        Ok(Box::pin(A::handle(user, A::Input::decode(values)?)))
    }

    fn json_schema(&self) -> Schema {
        A::Input::json_schema()
    }
}
