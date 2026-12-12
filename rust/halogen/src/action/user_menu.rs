//! The actions of the user menu, which run for the logged-in user on no record.

use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use serde_json::{Map, Value};

use super::definition::{self, RecordFn};
use super::run::{assert_no_uploads, check_modal};
use super::{ActionDefinition, ActionName, ActionResult, Input, RateLimit, Relationships, assert_not_builtin};
use crate::form::Form;
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::resource::BoxFuture;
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

/// An action of the user menu with its type erased, which `MenuItem::action` made.
pub(crate) struct MenuAction<U> {
    schema: schema::Action,
    /// The trigger's label, which each request words in its locale.
    label: Option<Label>,
    visible: Option<Box<RecordFn<()>>>,
    disabled: Option<Box<RecordFn<()>>>,
    rate_limit: Option<RateLimit>,
    runner: Box<dyn Runner<U>>,
}

impl<U: PanelUser> MenuAction<U> {
    /// The action `A`.
    ///
    /// # Panics
    ///
    /// When `A` takes the name of a built-in action, or its modal can't be submitted: its fields'
    /// conditions read one another in a cycle, or a field is `unique`, or a relationship select,
    /// which needs a resource of its records.
    pub(crate) fn new<A: UserMenuAction<U>>() -> Self {
        assert_not_builtin::<A>(A::NAME);
        let definition = A::definition(ActionDefinition::new());
        check_modal(A::NAME, definition.form.as_ref());
        assert_no_uploads(A::NAME, definition.form.as_ref(), "the user menu's actions");
        if let Some(field) = definition
            .form
            .iter()
            .flat_map(Form::fields)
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
            label: definition.trigger_label(),
            visible: definition.visible,
            disabled: definition.disabled,
            rate_limit: definition.rate_limit,
            runner: Box::new(Typed::<A, U> {
                form: definition.form,
                action: PhantomData,
            }),
        }
    }

    /// The action's name on the wire.
    pub(crate) fn name(&self) -> &str {
        &self.schema.name
    }

    /// The action as `user` receives it in the menu, with its modal as they may see it, or `None` when
    /// it is hidden from them or its `authorize` denies them.
    pub(crate) async fn to_schema_for(&self, user: &U) -> laravel::Result<Option<schema::Action>> {
        if !self.is_visible() || !self.runner.authorize(user).await?.allowed() {
            return Ok(None);
        }
        let mut action = definition::localized(self.schema.clone(), self.label.as_ref());
        action.schema = self.runner.modal_for(user).await?;
        Ok(Some(action))
    }

    /// Runs the action for `user` with the modal's `input`, once it checks that the menu offers it to
    /// them: a hidden, disabled or denied action is a `403`, and a run over its rate limit a `429`.
    pub(crate) async fn run(&self, user: &U, input: Map<String, Value>) -> laravel::Result<ActionResult> {
        if !self.is_visible() || self.disabled.as_ref().is_some_and(|disabled| disabled(&())) {
            return Err(laravel::abort(403));
        }
        self.runner.authorize(user).await?.authorize()?;
        crate::auth::confirmation::require::<U>(&self.schema, None).await?;
        super::run::throttle(self.rate_limit.as_ref(), user, &format!("user-menu|{}", self.name())).await?;
        self.runner.run(user, input).await
    }

    fn is_visible(&self) -> bool {
        self.visible.as_ref().is_none_or(|visible| visible(&()))
    }
}

/// The typed half of a [`MenuAction`]: the action's own `authorize` and `handle`.
trait Runner<U>: Send + Sync {
    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access>;

    fn modal_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Option<Vec<schema::Component>>>;

    fn run<'a>(&'a self, user: &'a U, input: Map<String, Value>) -> BoxFuture<'a, ActionResult>;
}

struct Typed<A: UserMenuAction<U>, U: PanelUser> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, U)>,
}

impl<A: UserMenuAction<U>, U: PanelUser> Runner<U> for Typed<A, U> {
    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user))
    }

    fn modal_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(super::run::modal_for(self.form.as_ref(), user))
    }

    fn run<'a>(&'a self, user: &'a U, input: Map<String, Value>) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            let input =
                super::run::validate::<A::Input, _>(self.form.as_ref(), user, input, &Relationships::none()).await?;
            A::handle(user, input).await
        })
    }
}
