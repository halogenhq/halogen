//! The actions in a page's header, schema or custom, which run on no record.

use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use serde_json::{Map, Value};

use super::record_less::{RecordLessAction, Runner};
use super::{ActionDefinition, ActionName, ActionResult, Input, Relationships, assert_not_builtin};
use crate::form::{FileRules, Form};
use crate::page::PanelPage;
use crate::resource::BoxFuture;
use crate::schema;

/// An action in the header of the page `P`, a schema [`Page`](crate::Page) or a
/// [`CustomPage`](crate::custom::CustomPage), such as sending a test email from a settings page. It
/// runs on no record: `authorize` decides whether the user may run it, and `handle` runs it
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
///         Ok(ActionResult::none())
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
pub trait PageAction<P: PanelPage>: ActionName + Send + Sync + 'static {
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

/// The actions in the header of the page `P`, schema or custom, in their order.
pub struct PageActions<P: PanelPage> {
    actions: Vec<RecordLessAction<P::User>>,
}

impl<P: PanelPage> PageActions<P> {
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
            self.actions.iter().all(|action| action.name() != A::NAME),
            "the action `{}` is added twice",
            A::NAME,
        );
        let (action, form) = RecordLessAction::defined(A::NAME, A::definition(ActionDefinition::new()));
        if let Some(field) = form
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
        self.actions.push(action.with_runner(Box::new(Typed::<A, P> {
            form,
            action: PhantomData,
        })));
        self
    }

    /// The actions as the schema has them, with every field of their modals.
    pub(crate) fn to_schema(&self) -> Vec<schema::ActionItem> {
        self.actions.iter().map(|action| action.schema.clone().into()).collect()
    }

    /// The actions that the page shows `user`, as the page receives them, with their modals as `user`
    /// may see them.
    pub(crate) async fn to_schema_for(&self, user: &P::User) -> laravel::Result<Vec<schema::ActionItem>> {
        let mut items = Vec::new();
        for action in &self.actions {
            if action.page_state(user).await?.is_some() {
                items.push(action.schema_for(user).await?.into());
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
            .find(|action| action.name() == name)
            .ok_or_else(|| laravel::abort(404))?;
        action.authorize(user).await?;
        action.throttle(user, &format!("page:{}", P::SLUG)).await?;
        action
            .run(user, input, &Relationships::for_page_action(P::SLUG, name))
            .await
    }

    /// The rules of the file field at `path` of the modal of the action named `name`, for which
    /// `user` uploads a file, once it checks that the page offers the action to them, as a run does.
    pub(crate) async fn upload_rules(&self, user: &P::User, name: &str, path: &str) -> laravel::Result<FileRules> {
        let action = self
            .actions
            .iter()
            .find(|action| action.name() == name)
            .ok_or_else(|| laravel::abort(404))?;
        action.upload_rules(user, path).await
    }
}

impl<P: PanelPage> Default for PageActions<P> {
    fn default() -> Self {
        Self::new()
    }
}

struct Typed<A: PageAction<P>, P: PanelPage> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, P)>,
}

impl<A: PageAction<P>, P: PanelPage> Runner<P::User> for Typed<A, P> {
    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user))
    }

    fn modal_for<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(super::modal_for(self.form.as_ref(), user))
    }

    fn run<'a>(
        &'a self,
        user: &'a P::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, P::User>,
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            let (input, files) = super::validate_with_files(self.form.as_ref(), user, input, relationships).await?;
            files.settle(A::handle(user, input).await).await
        })
    }

    fn upload_rules<'a>(&'a self, user: &'a P::User, path: &'a str) -> BoxFuture<'a, FileRules> {
        Box::pin(super::modal_upload_rules(self.form.as_ref(), user, path))
    }
}
