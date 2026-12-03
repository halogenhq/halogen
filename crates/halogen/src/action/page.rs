//! The actions in a schema page's header, which run on no record.

use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use laravel::rate_limit::Limit;
use serde_json::{Map, Value};

use super::definition::RecordFn;
use super::{ActionDefinition, ActionName, ActionResult, Input, Relationships, assert_not_builtin, check_modal};
use crate::form::Form;
use crate::page::Page;
use crate::resource::BoxFuture;
use crate::schema;

/// An action in the header of the schema page `P`, such as sending a test email from a settings
/// page. It runs on no record: `authorize` decides whether the user may run it, and `handle` runs it
/// with the input its modal collects.
///
/// ```ignore
/// #[derive(Action)]
/// pub struct RegenerateApiToken;
///
/// impl PageAction<ProfilePage> for RegenerateApiToken {
///     type Input = ();
///
///     fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
///         definition.icon(Icon::KeyRound).requires_confirmation()
///     }
///
///     async fn authorize(_user: &User) -> laravel::Result<Access> {
///         Ok(Access::allow())
///     }
///
///     async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
///         user.clone().update().api_token(Some(laravel::str::random(40))).await?;
///         Ok(ActionResult::default())
///     }
/// }
/// ```
///
/// The page lists it in `fn header_actions(actions: PageActions<Self>) -> PageActions<Self>`, as
/// `actions.add::<RegenerateApiToken>()`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action of the page `{P}`",
    label = "no `impl halogen::action::PageAction<{P}>` for this type",
    note = "implement `halogen::action::PageAction<{P}>` for `{Self}`, and add it to the page's `header_actions`"
)]
pub trait PageAction<P: Page>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives: `()` for no modal, or a struct
    /// that derives `halogen::Input`.
    type Input: Input;

    /// How the action shows, built on `definition`. Its `visible` and `disabled` closures receive `&()`.
    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input>;

    /// Whether `user` may run the action. A user it denies doesn't see the action, and a request that
    /// runs it anyway gets a `403` with the denial's message.
    fn authorize(user: &P::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action, with the modal's validated `input`.
    fn handle(user: &P::User, input: Self::Input) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// The actions in the header of the schema page `P`, in their order.
pub struct PageActions<P: Page> {
    actions: Vec<HeaderAction<P>>,
}

impl<P: Page> PageActions<P> {
    /// No actions.
    pub fn new() -> Self {
        Self { actions: Vec::new() }
    }

    /// Adds the action `A`.
    ///
    /// # Panics
    ///
    /// When the page has an action of the same name, when `A` takes the name of a built-in action, or
    /// when the action's modal can't be submitted: its fields' conditions read one another in a
    /// cycle, or a field is `unique`, or a relationship select, which needs a resource of its records.
    pub fn add<A: PageAction<P>>(mut self) -> Self {
        assert_not_builtin::<A>(A::NAME);
        assert!(
            self.actions.iter().all(|action| action.schema.name != A::NAME),
            "the action `{}` is added twice",
            A::NAME,
        );
        let definition = A::definition(ActionDefinition::new());
        check_modal(A::NAME, definition.form.as_ref());
        if let Some(field) = definition
            .form
            .iter()
            .flat_map(Form::fields)
            .find(|field| field.relationship().is_some())
        {
            panic!(
                "the action `{}` can't show the relationship select `{}`: a page has no resource of its records",
                A::NAME,
                field.name(),
            );
        }
        self.actions.push(HeaderAction {
            schema: definition.to_schema(A::NAME),
            visible: definition.visible,
            disabled: definition.disabled,
            rate_limit: definition.rate_limit,
            runner: Box::new(Typed::<A, P> {
                form: definition.form,
                action: PhantomData,
            }),
        });
        self
    }

    /// The actions as the schema has them, with every field of their modals.
    pub(crate) fn to_schema(&self) -> Vec<schema::ActionItem> {
        self.actions.iter().map(|action| action.schema.clone().into()).collect()
    }

    /// The actions that `user` may run, as the page receives them, with their modals as `user` may see
    /// them, and disabled where their `disabled` closure says so.
    pub(crate) async fn to_schema_for(&self, user: &P::User) -> laravel::Result<Vec<schema::ActionItem>> {
        let mut items = Vec::new();
        for action in &self.actions {
            if action.is_visible() && action.runner.authorize(user).await?.allowed() {
                let mut schema = action.schema.clone();
                schema.schema = action.runner.modal_for(user).await?;
                items.push(schema.into());
            }
        }
        Ok(items)
    }

    /// Runs the action named `name` for `user` with the modal's `input`, once it checks that the page
    /// offers it to `user`: an unknown action is a `404`, and one that is hidden, disabled or denied
    /// a `403`. A run over the action's rate limit is a `429`.
    pub(crate) async fn run(
        &self,
        user: &P::User,
        name: &str,
        input: Map<String, Value>,
    ) -> laravel::Result<ActionResult> {
        let action = self
            .actions
            .iter()
            .find(|action| action.schema.name == name)
            .ok_or_else(|| laravel::abort(404))?;
        if !action.is_visible() || action.is_disabled() {
            return Err(laravel::abort(403));
        }
        action.runner.authorize(user).await?.authorize()?;
        super::throttle(action.rate_limit, user, &format!("page:{}|{name}", P::SLUG)).await?;
        action.runner.run(user, input).await
    }
}

impl<P: Page> Default for PageActions<P> {
    fn default() -> Self {
        Self::new()
    }
}

/// An action that [`PageActions::add`] registered, with its type erased.
struct HeaderAction<P: Page> {
    schema: schema::Action,
    visible: Option<Box<RecordFn<()>>>,
    disabled: Option<Box<RecordFn<()>>>,
    rate_limit: Option<Limit>,
    runner: Box<dyn Runner<P>>,
}

impl<P: Page> HeaderAction<P> {
    fn is_visible(&self) -> bool {
        self.visible.as_ref().is_none_or(|visible| visible(&()))
    }

    fn is_disabled(&self) -> bool {
        self.disabled.as_ref().is_some_and(|disabled| disabled(&()))
    }
}

/// The typed half of a [`HeaderAction`]: the action's own `authorize` and `handle`.
trait Runner<P: Page>: Send + Sync {
    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access>;

    fn modal_for<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Option<Vec<schema::Component>>>;

    fn run<'a>(&'a self, user: &'a P::User, input: Map<String, Value>) -> BoxFuture<'a, ActionResult>;
}

struct Typed<A: PageAction<P>, P: Page> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, P)>,
}

impl<A: PageAction<P>, P: Page> Runner<P> for Typed<A, P> {
    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user))
    }

    fn modal_for<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(super::modal_for(self.form.as_ref(), user))
    }

    fn run<'a>(&'a self, user: &'a P::User, input: Map<String, Value>) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            let input = super::validate::<A::Input, _>(self.form.as_ref(), user, input, &Relationships::none()).await?;
            A::handle(user, input).await
        })
    }
}
