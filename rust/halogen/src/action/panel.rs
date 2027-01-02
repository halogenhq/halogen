use std::any::TypeId;
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use schemars::Schema;
use serde_json::{Map, Value};

use super::definition::{self, Words};
use super::record_less::Runner;
use super::result::Answers;
use super::run::{
    RunInput, assert_no_option_forms, assert_no_uploads, check_modal, input_json_schema, modal_for, ran_on_panel,
    throttle, validated,
};
use super::{ActionDefinition, ActionName, ActionResult, Input, RateLimit, assert_not_builtin};
use crate::activity_log::timeline::RunLabel;
use crate::form::FormSpec;
use crate::macro_support::hooked;
use crate::panel::{AbilityList, AnyPanel, Decider};
use crate::records::{ActionTarget, ExposedAction};
use crate::resource::{BoxFuture, ErasedRecord, RecordFn};
use crate::schema;
use crate::{PanelUser, PolicyAbility};

/// An action of the panel, which runs for the logged-in user, on no record and no page, such as clearing
/// their drafts. `authorize` decides who may run it, and `handle` runs it, with the input that its
/// modal collects.
///
/// [`MenuItem::action`](crate::MenuItem::action) shows it in the user menu or the tenant menu, where one
/// without a modal or a confirmation runs as soon as it is picked, and
/// [`Panel::action`](crate::Panel::action) keeps it for the panel's API and MCP server alone.
///
/// ```ignore
/// #[derive(Action)]
/// pub struct ClearMyDrafts;
///
/// impl PanelAction<User> for ClearMyDrafts {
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
    message = "`{Self}` isn't an action of the panel of `{U}`",
    label = "no `impl halogen::action::PanelAction<{U}>` for this type",
    note = "implement `halogen::action::PanelAction<{U}>` for `{Self}`, and add it with `MenuItem::action` or `Panel::action`"
)]
pub trait PanelAction<U: PanelUser>: ActionName + Send + Sync + 'static {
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

pub(crate) struct AnyPanelAction<U> {
    schema: schema::Action,
    words: Words,
    visible: Option<RecordFn<bool>>,
    disabled: Option<RecordFn<bool>>,
    rate_limit: Option<RateLimit>,
    form: Option<FormSpec>,
    runner: Box<dyn Runner<U>>,
    destructive: bool,
    without_database_transactions: bool,
    answers: Answers,
}

impl<U: PanelUser> AnyPanelAction<U> {
    #[track_caller]
    pub(crate) fn new<A: PanelAction<U>>() -> Self {
        assert_not_builtin(TypeId::of::<A>(), A::NAME);
        let definition = A::definition(ActionDefinition::new()).spec;
        check_modal(A::NAME, definition.form.as_ref());
        assert_no_option_forms(A::NAME, definition.form.as_ref());
        assert_no_uploads(A::NAME, definition.form.as_ref(), "the panel's actions");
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
            !definition.downloads,
            "the action `{}` is the panel's own, which downloads no file: only a resource's or a page's action does",
            A::NAME,
        );
        assert!(
            !definition.queued && definition.run == super::queued::RunOptions::default(),
            "the action `{}` is the panel's own, which runs during the request: only a resource's or a page's \
             action runs on the queue",
            A::NAME,
        );
        Self {
            schema: definition.to_schema(A::NAME),
            answers: definition.answers(),
            words: definition.words(),
            visible: definition.visible,
            disabled: definition.disabled,
            rate_limit: definition.rate_limit,
            form: definition.form,
            runner: Box::new(Typed::<A, U>(PhantomData)),
            destructive: definition.destructive,
            without_database_transactions: definition.without_database_transactions,
        }
    }

    pub(crate) fn name(&self) -> &str {
        &self.schema.name
    }

    pub(crate) fn abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        list.user(
            self.runner.ability(),
            Some(Decider::Type(self.runner.action_type())),
            move |user| Box::pin(async move { Ok(self.runner.authorize(user).await?.allowed()) }),
        );
    }

    pub(crate) fn run_label(&self) -> (String, RunLabel) {
        RunLabel::of(definition::localized(self.schema.clone(), &self.words))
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

    // As a client outside the panel's pages sees it, once `user` may run it.
    pub(crate) async fn exposed(&self, user: &U) -> laravel::Result<ExposedAction> {
        self.authorize(user).await?;
        let input = input_json_schema(self.form.as_ref(), user, || self.runner.json_schema()).await?;
        let mut schema = definition::localized(self.schema.clone(), &self.words);
        schema.schema = modal_for(self.form.as_ref(), user).await?;
        Ok(ExposedAction {
            reveals: self.answers.reveals,
            ..ExposedAction::of(schema, ActionTarget::Resource, self.destructive, Some(input.to_value()))
        })
    }

    async fn authorize(&self, user: &U) -> laravel::Result<()> {
        let is_disabled = self
            .disabled
            .as_ref()
            .is_some_and(|disabled| disabled.call(&ErasedRecord::none()));
        if !self.is_visible() || is_disabled {
            return Err(laravel::abort(403));
        }
        self.runner.authorize(user).await?.authorize()
    }

    pub(crate) fn modal_form(&self) -> Option<(&str, &FormSpec)> {
        Some((self.name(), self.form.as_ref()?))
    }

    pub(crate) async fn form_for(&self, user: &U) -> laravel::Result<&FormSpec> {
        self.authorize(user).await?;
        self.form.as_ref().ok_or_else(|| laravel::abort(404))
    }

    async fn run(&self, user: &U, input: RunInput) -> laravel::Result<ActionResult> {
        self.authorize(user).await?;
        let check = input.check.as_ref();
        crate::accounts::confirmation::require::<U>(&self.schema, None, check).await?;
        throttle(self.rate_limit.as_ref(), user, &format!("panel|{}", self.name()), check).await?;
        let values = validated(self.form.as_ref(), user, input).await?;
        let result = self.runner.run(user, values)?.await?.declared(self.answers)?;
        ran_on_panel(user, self.name()).await?;
        Ok(result)
    }

    // In the transaction that the panel's writes run in, as a page's actions do.
    pub(crate) async fn run_in(&self, panel: &AnyPanel<U>, user: &U, input: RunInput) -> laravel::Result<ActionResult> {
        let transactions = panel.writes.database_transactions && !self.without_database_transactions;
        crate::page::transaction(transactions, Box::pin(self.run(user, input))).await
    }

    fn is_visible(&self) -> bool {
        self.visible
            .as_ref()
            .is_none_or(|visible| visible.call(&ErasedRecord::none()))
    }
}

struct Typed<A, U>(PhantomData<fn() -> (A, U)>);

impl<A: PanelAction<U>, U: PanelUser> Runner<U> for Typed<A, U> {
    fn ability(&self) -> Option<PolicyAbility> {
        PolicyAbility::authorize(A::OWNER, false)
    }

    fn action_type(&self) -> TypeId {
        TypeId::of::<A>()
    }

    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access> {
        hooked(self.ability(), Some(user), Box::pin(A::authorize(user)))
    }

    fn run<'a>(&'a self, user: &'a U, values: Map<String, Value>) -> laravel::Result<BoxFuture<'a, ActionResult>> {
        Ok(Box::pin(A::handle(user, A::Input::decode(values)?)))
    }

    fn json_schema(&self) -> Schema {
        A::Input::json_schema()
    }
}
