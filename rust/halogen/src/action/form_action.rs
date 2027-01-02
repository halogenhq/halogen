use std::any::{Any, TypeId, type_name};
use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use laravel::auth::Access;
use serde_json::{Map, Value};

use super::definition::{self, Authorization, Denied, Words};
use super::input::Input;
use super::run::{RunInput, check_modal, validated};
use super::trigger::{Trigger, trigger_methods};
use super::{ActionDefinition, ActionName, ActionResult, RateLimit, assert_not_builtin};
use crate::form::state::Reach;
use crate::form::{Derive, Field, FieldAccess, FormSpec, FormState, Items, Operation, uploads};
use crate::i18n::Label;
use crate::icon_nodes;
use crate::macro_support::hooked;
use crate::model_column::{ModelColumn, Text};
use crate::panel::Decider;
use crate::resource::{BoxFuture, ErasedRecord, RecordFn};
use crate::schema::{self, FormActionResult, FormTransform, RecordActionState, names};
use crate::{PanelUser, PolicyAbility};

/// An action in a form of the model `M`, such as regenerating a staff member's API token beside
/// its field. It runs on the server with the form's state as the browser holds it, typed by the
/// model's columns, and changes it as a live field's
/// [`after_state_updated`](crate::form::TextInput::after_state_updated) does: the page shows the
/// values it sets, unsaved, and the save writes them.
///
/// ```ignore
/// #[derive(Action)]
/// pub struct RegenerateApiToken;
///
/// impl FormAction<User> for RegenerateApiToken {
///     type User = User;
///     type Input = ();
///
///     fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
///         definition.label("Regenerate").icon(Icon::RefreshCw).icon_button()
///     }
///
///     async fn authorize(user: &User, member: Option<&User>) -> laravel::Result<Access> {
///         Ok(UserPolicy::manage_api_tokens(user))
///     }
///
///     async fn handle(state: &mut FormState<User>, _user: &User, _: ()) -> laravel::Result<ActionResult> {
///         state.set(User::api_token, laravel::str::random(40));
///         Ok(ActionResult::none())
///     }
/// }
///
/// TextInput::new(User::api_token).suffix_action::<RegenerateApiToken>()
/// ```
///
/// A field shows it beside its hint (`hint_action`), or a text input before or after its input
/// (`prefix_action`, `suffix_action`), and `FormActions::new().add::<A>()` shows it in a row among the
/// form's components. The create and edit pages of a resource and a schema page that submits run
/// form actions, at `{form}/form-actions/{name}`; any other form fails to boot. An action shows on
/// the page when `authorize` allows it, on the record being edited or on none, on a create page or
/// a schema page, and as its definition's `visible` and `disabled` closures, which receive `&()`,
/// say. A request that runs it anyway is authorized as the page's save, then as the page shows it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action of a form of `{M}`",
    label = "no `impl halogen::action::FormAction<{M}>` for this type",
    note = "implement `halogen::action::FormAction<{M}>` for `{Self}`, whose `handle` takes a `&mut FormState<{M}>`"
)]
pub trait FormAction<M>: ActionName + Send + Sync + 'static {
    /// The panel's user, whom `authorize` and `handle` receive. A panel of another user fails to boot.
    type User: Send + Sync + 'static;

    /// What the action's modal collects, which `handle` receives: `()` for no modal, or a struct that
    /// derives `halogen::Input`.
    type Input: Input;

    /// How the action shows, built on `definition`, with the fields of its modal. They work in the
    /// browser alone, so none searches its options, uploads files, has an `after_state_updated` or
    /// asks a policy.
    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input>;

    /// Whether `user` may run the action on the form of `record`, the record of an edit page, or
    /// `None` on a create page or a schema page. `Access::deny`'s message is the error of a request
    /// that runs it anyway, and the tooltip or toast of an action marked `authorization_tooltip()` or
    /// `authorization_notification()`.
    fn authorize(user: &Self::User, record: Option<&M>) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action on the form's `state`: what it sets, the page shows as if the user had
    /// entered it. Its toast shows on the page, and its redirect leaves the page as a link would.
    fn handle(
        state: &mut FormState<M>,
        user: &Self::User,
        input: Self::Input,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// An action in a form of the model `M` that the browser runs alone, without a request: a typed
/// transform of the form's state, such as copying a field's value or filling a slug from the title.
///
/// ```ignore
/// TextInput::new(Post::slug).hint_client_action(
///     ClientAction::set("Generate from title", Post::slug, Post::title, Derive::Slug).icon(Icon::WandSparkles),
/// )
/// ```
///
/// Nothing that it does reaches the server until the user saves, which validates the values it set
/// as any other. Its name is its label in kebab case by the contract's naming rule.
pub struct ClientAction<M> {
    name: String,
    trigger: Trigger,
    transform: FormTransform,
    model: std::marker::PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for ClientAction<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ClientAction")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<M> ClientAction<M> {
    fn new(label: Label, transform: FormTransform) -> Self {
        Self {
            name: names::kebab(&label.english()),
            trigger: Trigger {
                label: Some(label),
                ..Trigger::default()
            },
            transform,
            model: std::marker::PhantomData,
        }
    }

    /// An action labelled `label`, that sets the field of `column` from that of `from`, as
    /// `using` turns its value, as if the user had typed it: `set("Generate from title", Post::slug,
    /// Post::title, Derive::Slug)`.
    pub fn set<C, F>(label: impl Into<Label>, column: C, from: F, using: Derive) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
        F: ModelColumn<M>,
        F::Value: Text,
    {
        Self::new(
            label.into(),
            FormTransform::Set {
                field: column.name().to_owned(),
                from: from.name().to_owned(),
                using,
            },
        )
    }

    /// An action labelled `label`, that copies the value of `column`'s field
    /// to the clipboard.
    pub fn copy<C: ModelColumn<M>>(label: impl Into<Label>, column: C) -> Self {
        Self::new(
            label.into(),
            FormTransform::Copy {
                field: column.name().to_owned(),
            },
        )
    }

    trigger_methods!();

    fn to_schema(&self) -> schema::FormAction {
        schema::FormAction {
            action: schema::Action {
                name: self.name.clone(),
                label: self.trigger.label.as_ref().map(Label::text).unwrap_or_default(),
                icon: self.trigger.icon,
                color: self.trigger.color,
                view: self.trigger.view,
                tooltip: self.trigger.tooltip.as_ref().map(Label::text),
                ..schema::Action::default()
            },
            transform: Some(self.transform.clone()),
        }
    }
}

type AuthorizeFn =
    dyn for<'a> Fn(&'a (dyn Any + Send + Sync), Option<&'a ErasedRecord<'a>>) -> BoxFuture<'a, Access> + Send + Sync;

type HandleFn = dyn for<'s> Fn(
        &'s mut FormState<()>,
        &'s (dyn Any + Send + Sync),
        Map<String, Value>,
    ) -> laravel::Result<BoxFuture<'s, ActionResult>>
    + Send
    + Sync;

/// An action of a form, with its types erased: a [`FormAction`] that runs on the server, or a
/// [`ClientAction`] that the browser runs alone. The form holds it where it shows: on a field, or
/// in a row of [`FormActions`](crate::form::FormActions).
#[derive(Clone)]
pub struct FormActionEntry {
    schema: schema::FormAction,
    words: Words,
    field: Option<&'static str>,
    hidden_on: Vec<Operation>,
    server: Option<Arc<Server>>,
}

struct Server {
    visible: Option<RecordFn<bool>>,
    disabled: Option<RecordFn<bool>>,
    authorization: Authorization,
    rate_limit: Option<RateLimit>,
    user: TypeId,
    user_type: &'static str,
    ability: Option<PolicyAbility>,
    action: TypeId,
    form: Option<FormSpec>,
    authorize: Box<AuthorizeFn>,
    handle: Box<HandleFn>,
}

impl FormActionEntry {
    /// The action's own `authorize`, which the panel's hooks answer first, on the record that the form
    /// edits or on none: none for an action that the browser runs alone.
    pub(crate) fn ability(&self) -> Option<PolicyAbility> {
        self.server.as_ref()?.ability
    }

    pub(crate) fn decider(&self) -> Option<Decider> {
        Some(Decider::Type(self.server.as_ref()?.action))
    }

    pub(crate) fn server<A, M>(field: Option<&'static str>) -> Self
    where
        A: FormAction<M>,
        M: Send + Sync + 'static,
    {
        assert_not_builtin(TypeId::of::<A>(), A::NAME);
        let definition = A::definition(ActionDefinition::new()).spec;
        assert!(
            definition.fill.is_none()
                && definition.footers.is_empty()
                && !definition.requires_version
                && definition.optimistic.is_none(),
            "the form action `{}` runs on the form's state: remove its `fill_with`, `extra_footer_action`, \
             `requires_version` and `optimistic`",
            A::NAME,
        );
        check_modal(A::NAME, definition.form.as_ref());
        if let Some(problem) = definition
            .form
            .as_ref()
            .and_then(|form| browser_problem(form, &format!("the form action `{}`'s modal", A::NAME)))
        {
            panic!("{problem}");
        }
        definition.assert_no_transaction_to_leave(A::NAME);
        assert!(
            !definition.downloads && !definition.reveals,
            "the form action `{}` downloads no file and reveals no value: it runs on the form's state, so make it an \
             action of the page",
            A::NAME,
        );
        assert!(
            !definition.queued && definition.run == super::queued::RunOptions::default(),
            "the form action `{}` runs beside a field, as the form changes: only an action of a resource's rows, \
             toolbar or header, or of a page's header, runs on the queue",
            A::NAME,
        );
        let action = definition.to_schema(A::NAME);
        let words = definition.words();
        assert!(
            action.key_bindings.is_empty(),
            "the form action `{}` has no key bindings: only a page's and a table's actions have",
            A::NAME,
        );
        assert!(
            !action.slide_over,
            "the form action `{}` opens its modal as a dialog: remove its `slide_over`",
            A::NAME,
        );
        Self {
            schema: schema::FormAction {
                action,
                transform: None,
            },
            words,
            field,
            hidden_on: Vec::new(),
            server: Some(Arc::new(Server {
                visible: definition.visible,
                disabled: definition.disabled,
                authorization: definition.authorization,
                rate_limit: definition.rate_limit,
                user: TypeId::of::<A::User>(),
                user_type: type_name::<A::User>(),
                ability: PolicyAbility::authorize(A::OWNER, true),
                action: TypeId::of::<A>(),
                form: definition.form,
                authorize: Box::new(|user, record| {
                    Box::pin(async move {
                        let user = user_of::<A, M>(user)?;
                        let record = record.map(ErasedRecord::downcast_ref::<M>).transpose()?;
                        let check = Box::pin(A::authorize(user, record));
                        hooked(PolicyAbility::authorize(A::OWNER, true), Some(user), check).await
                    })
                }),
                handle: Box::new(|state, user, input| {
                    let user = user_of::<A, M>(user)?;
                    let input = A::Input::decode(input)?;
                    Ok(Box::pin(async move {
                        let mut typed = std::mem::replace(state, FormState::empty()).of::<M>();
                        let result = A::handle(&mut typed, user, input).await;
                        *state = typed.of();
                        result
                    }))
                }),
            })),
        }
    }

    pub(crate) fn client<M>(action: &ClientAction<M>) -> Self {
        Self {
            schema: action.to_schema(),
            words: action.trigger.words(),
            field: None,
            hidden_on: Vec::new(),
            server: None,
        }
    }

    /// The action's wire name, such as `regenerate-api-token`.
    pub fn name(&self) -> &str {
        &self.schema.action.name
    }

    pub(crate) fn to_schema(&self) -> schema::FormAction {
        let mut action = definition::localized(self.schema.action.clone(), &self.words);
        if let Some(form) = self.server.as_ref().and_then(|server| server.form.as_ref()) {
            action.schema = Some(form.to_schema().components);
        }
        schema::FormAction {
            action,
            transform: self.schema.transform.clone(),
        }
    }

    pub(crate) fn hide_on(&mut self, operation: Operation) {
        if !self.hidden_on.contains(&operation) {
            self.hidden_on.push(operation);
        }
    }

    pub(crate) fn runs_on_server(&self) -> bool {
        self.server.is_some()
    }

    fn is_reached(&self, reach: &Reach<'_>) -> bool {
        let operation = reach.operation();
        operation != Operation::View
            && !self.hidden_on.contains(&operation)
            && self.field.is_none_or(|field| reach.is_shown(field))
    }

    async fn state(
        &self,
        server: &Server,
        user: &(dyn Any + Send + Sync),
        record: Option<&ErasedRecord<'_>>,
    ) -> laravel::Result<Option<RecordActionState>> {
        if server
            .visible
            .as_ref()
            .is_some_and(|visible| !visible.call(&ErasedRecord::none()))
        {
            return Ok(None);
        }
        let access = (server.authorize)(user, record).await?;
        if !access.allowed() {
            return Ok(
                match (server.authorization.denied, server.authorization.message(access)) {
                    (Denied::Tooltip, Some(message)) => Some(RecordActionState {
                        disabled: true,
                        tooltip: Some(message),
                        ..RecordActionState::default()
                    }),
                    (Denied::Notification, Some(message)) => Some(RecordActionState {
                        authorization_notification: Some(message),
                        ..RecordActionState::default()
                    }),
                    _ => None,
                },
            );
        }
        Ok(Some(RecordActionState {
            disabled: server
                .disabled
                .as_ref()
                .is_some_and(|disabled| disabled.call(&ErasedRecord::none())),
            ..RecordActionState::default()
        }))
    }
}

impl fmt::Debug for FormActionEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FormActionEntry")
            .field("name", &self.name())
            .field("field", &self.field)
            .field("runs_on_server", &self.runs_on_server())
            .finish()
    }
}

fn user_of<A: FormAction<M>, M>(user: &(dyn Any + Send + Sync)) -> laravel::Result<&A::User> {
    user.downcast_ref::<A::User>().ok_or_else(|| {
        laravel::abort_with(
            500,
            format!(
                "the form action `{}` takes a `{}`, not the panel's user",
                A::NAME,
                type_name::<A::User>()
            ),
        )
    })
}

pub(crate) struct FormActionRunner<'a> {
    actions: Vec<&'a FormActionEntry>,
    reach: Reach<'a>,
}

impl<'a> FormActionRunner<'a> {
    pub(crate) fn new(
        actions: Vec<&'a FormActionEntry>,
        fields: &'a [&'a Field],
        access: &'a FieldAccess,
        operation: Operation,
    ) -> Self {
        Self {
            actions,
            reach: Reach::new(fields, access, operation),
        }
    }

    pub(crate) async fn states(
        &self,
        user: &(dyn Any + Send + Sync),
        record: Option<&ErasedRecord<'_>>,
    ) -> laravel::Result<BTreeMap<String, RecordActionState>> {
        let mut states = BTreeMap::new();
        for action in &self.actions {
            let Some(server) = action.server.as_deref().filter(|_| action.is_reached(&self.reach)) else {
                continue;
            };
            if let Some(state) = action.state(server, user, record).await? {
                states.insert(action.name().to_owned(), state);
            }
        }
        Ok(states)
    }

    pub(crate) async fn run<U: PanelUser>(
        &self,
        user: &U,
        record: Option<&ErasedRecord<'_>>,
        name: &str,
        scope: &str,
        state: Map<String, Value>,
        input: Map<String, Value>,
    ) -> laravel::Result<FormActionResult> {
        let (action, server) = self
            .actions
            .iter()
            .filter(|action| action.name() == name && action.is_reached(&self.reach))
            .find_map(|action| Some((&action.schema.action, action.server.as_deref()?)))
            .ok_or_else(|| laravel::abort(404))?;
        let erased: &(dyn Any + Send + Sync) = user;
        if server
            .visible
            .as_ref()
            .is_some_and(|visible| !visible.call(&ErasedRecord::none()))
        {
            return Err(laravel::abort(403));
        }
        (server.authorize)(erased, record).await?.authorize()?;
        if server
            .disabled
            .as_ref()
            .is_some_and(|disabled| disabled.call(&ErasedRecord::none()))
        {
            return Err(laravel::abort(403));
        }
        // A form action's route takes no Precognition request.
        crate::accounts::confirmation::require::<U>(action, None, None).await?;
        super::run::throttle(server.rate_limit.as_ref(), user, &format!("form:{scope}|{name}"), None).await?;
        let input = validated(server.form.as_ref(), user, RunInput::new(input)).await?;
        let mut state = self.reach.state(state, erased).await?;
        let panel = crate::panel::current::<U>().await?;
        let (notification, redirect) = (server.handle)(&mut state, erased, input)?.await?.into_visit(&*panel)?;
        Ok(FormActionResult {
            patch: self.reach.patch(state),
            notification: notification.map(|notification| {
                let notification = schema::Notification::from(notification);
                schema::Notification {
                    icon_nodes: icon_nodes::of(&notification),
                    ..notification
                }
            }),
            redirect,
        })
    }
}

pub(crate) fn problems<U: 'static>(owner: &str, actions: &[&FormActionEntry]) -> Vec<String> {
    let mut problems = Vec::new();
    let server: Vec<_> = actions.iter().filter(|action| action.runs_on_server()).collect();
    for (index, action) in server.iter().enumerate() {
        if server[..index].iter().any(|other| other.name() == action.name()) {
            problems.push(format!(
                "{owner} has the form action `{}` twice: show it once",
                action.name()
            ));
        }
        if let Some(server) = action
            .server
            .as_deref()
            .filter(|server| server.user != TypeId::of::<U>())
        {
            problems.push(format!(
                "{owner}'s form action `{}` takes a `{}`, but the panel's user is a `{}`: take the panel's user",
                action.name(),
                server.user_type,
                type_name::<U>(),
            ));
        }
    }
    problems
}

// A form action's modal has no routes of its own, so a field that asks the server or a policy for something wouldn't work.
fn browser_problem(form: &FormSpec, owner: &str) -> Option<String> {
    let mut names = Vec::new();
    collect_server_fields(form, "", &mut names);
    if !names.is_empty() {
        return Some(format!(
            "{owner} can't have the fields {}: they work in the browser alone, so none searches its options, uploads \
             files, as an editor with attachments does, has an `after_state_updated` or asks a policy. Ask for them on \
             the form itself",
            names.join(", ")
        ));
    }
    if asks_policy(form) {
        return Some(format!(
            "{owner} can't show a component by a policy, since it works in the browser alone: remove its `visible_for`"
        ));
    }
    form.steps()
        .any(|step| step.after_validation_hook().is_some())
        .then(|| format!("{owner} is validated as the action runs: remove the `after_validation` of its steps"))
}

// Whether a layout of `form` or of its lists' items asks a policy, even one that holds no field.
fn asks_policy(form: &FormSpec) -> bool {
    form.asks_policy()
        || form
            .fields()
            .filter_map(Field::items)
            .flat_map(Items::kinds)
            .any(|kind| asks_policy(kind.form))
}

// The fields of `form` and of its lists' items that ask the server or a policy for something.
fn collect_server_fields(form: &FormSpec, path: &str, names: &mut Vec<String>) {
    for field in form.fields() {
        let place = format!("{path}{}", field.name());
        if field.loads_options()
            || uploads(field)
            || field.state_hook().is_some()
            || field.own_abilities().next().is_some()
            || form.is_restricted(field.name())
        {
            names.push(format!("`{place}`"));
        }
        for kind in field.items().into_iter().flat_map(Items::kinds) {
            let inside = match kind.block {
                Some(block) => format!("{place}.{block}."),
                None => format!("{place}."),
            };
            collect_server_fields(kind.form, &inside, names);
        }
    }
}

/// Why nothing would run the server's form actions of `form`, `owner`'s, such as "the action
/// `publish`'s modal": only a resource's create and edit forms and the form of a schema page that
/// submits run them. `None` when it has none.
pub fn form_actions_problem(form: &FormSpec, owner: &str) -> Option<String> {
    let names: Vec<String> = form
        .actions()
        .filter(|action| action.runs_on_server())
        .map(|action| format!("`{}`", action.name()))
        .collect();
    (!names.is_empty()).then(|| {
        format!(
            "{owner} can't run the form actions {}: only a resource's create and edit forms and the form of a schema \
             page that submits run them",
            names.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use laravel::db::Json;
    use serde_json::json;

    use super::*;
    use crate::action::InputField;
    use crate::form::{Callout, Fieldset, Form, FormActions, FormComponent, FormValue, Repeater, TextInput};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;
    use crate::schema::Derive;

    struct Editor {
        is_admin: bool,
    }

    struct FillViews;

    impl ActionName for FillViews {
        const NAME: &'static str = "fill-views";
    }

    impl FormAction<Post> for FillViews {
        type User = Editor;
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition.label("Fill views").authorization_tooltip()
        }

        async fn authorize(user: &Editor, _: Option<&Post>) -> laravel::Result<Access> {
            Ok(if user.is_admin {
                Access::allow()
            } else {
                Access::deny("Only admins fill views")
            })
        }

        async fn handle(state: &mut FormState<Post>, _: &Editor, _: ()) -> laravel::Result<ActionResult> {
            let title = state.get(Post::TITLE).unwrap_or_default();
            state.set(Post::VIEWS, i32::try_from(title.len()).unwrap());
            Ok(ActionResult::none())
        }
    }

    struct Clear;

    impl ActionName for Clear {
        const NAME: &'static str = "clear";
    }

    impl FormAction<Post> for Clear {
        type User = Editor;
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition.label("Clear")
        }

        async fn authorize(user: &Editor, _: Option<&Post>) -> laravel::Result<Access> {
            Ok(if user.is_admin {
                Access::allow()
            } else {
                Access::deny("Only admins clear")
            })
        }

        async fn handle(state: &mut FormState<Post>, _: &Editor, _: ()) -> laravel::Result<ActionResult> {
            state.set(Post::BODY, "");
            Ok(ActionResult::none())
        }
    }

    fn form() -> Form<Post> {
        Form::new().components((
            TextInput::new(Post::TITLE)
                .hint_client_action(ClientAction::copy("Copy", Post::TITLE))
                .suffix_action::<FillViews>(),
            TextInput::new(Post::VIEWS),
            Fieldset::new("Body")
                .hidden_on(Operation::Edit)
                .schema((TextInput::new(Post::BODY), FormActions::new().add::<Clear>())),
        ))
    }

    fn states(form: &Form<Post>, access: &FieldAccess, operation: Operation, user: &Editor) -> Value {
        let fields: Vec<&Field> = form.fields().collect();
        let states =
            ready(FormActionRunner::new(form.spec.actions().collect(), &fields, access, operation).states(user, None));
        serde_json::to_value(states.unwrap()).unwrap()
    }

    #[test]
    fn a_field_shows_its_actions_where_it_places_them() {
        let field = TextInput::new(Post::BODY)
            .hint_client_action(ClientAction::set(
                "Generate from title",
                Post::BODY,
                Post::TITLE,
                Derive::Slug,
            ))
            .prefix_client_action(ClientAction::copy("Copy", Post::BODY))
            .suffix_action::<FillViews>();
        let schema = serde_json::to_value(Box::new(field).into_spec().to_schema()).unwrap();
        assert_eq!(
            schema["hintActions"],
            json!([{
                "name": "generate-from-title",
                "label": "Generate from title",
                "requiresConfirmation": false,
                "transform": { "type": "set", "field": "body", "from": "title", "using": "slug" },
            }])
        );
        assert_eq!(
            schema["prefixActions"][0]["transform"],
            json!({ "type": "copy", "field": "body" })
        );
        assert_eq!(schema["suffixActions"][0]["name"], "fill-views");
        assert_eq!(
            ClientAction::<Post>::copy("Copy the GitHub URL", Post::BODY).name,
            "copy-the-git-hub-url"
        );
        assert!(
            schema["suffixActions"][0].get("transform").is_none(),
            "it runs on the server"
        );
    }

    #[test]
    fn the_page_offers_the_actions_that_the_user_may_run() {
        let form = form();
        let access = FieldAccess::default();
        let admin = Editor { is_admin: true };
        assert_eq!(
            states(&form, &access, Operation::Create, &admin),
            json!({ "fill-views": {}, "clear": {} }),
            "a client action has no state to receive"
        );
        assert_eq!(
            states(&form, &access, Operation::Edit, &admin),
            json!({ "fill-views": {} }),
            "the row's fieldset leaves it out of the edit page"
        );
        assert_eq!(states(&form, &access, Operation::View, &admin), json!({}));

        let editor = Editor { is_admin: false };
        assert_eq!(
            states(&form, &access, Operation::Create, &editor),
            json!({ "fill-views": { "disabled": true, "tooltip": "Only admins fill views" } }),
            "a denied action is hidden, unless it shows why as a tooltip"
        );

        let hidden = Form::<Post>::new().components((TextInput::new(Post::TITLE)
            .hidden_on(Operation::Create)
            .suffix_action::<FillViews>(),));
        assert_eq!(
            states(&hidden, &access, Operation::Create, &admin),
            json!({}),
            "an action shows while its field does"
        );
    }

    #[test]
    fn a_form_names_the_actions_that_it_cant_tell_apart_or_run() {
        let twice = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).suffix_action::<Clear>(),
            FormActions::new()
                .add::<Clear>()
                .add_client(ClientAction::copy("Copy", Post::TITLE)),
        ));
        let actions: Vec<_> = twice.spec.actions().collect();
        assert_eq!(
            problems::<Editor>("PostResource's form", &actions),
            ["PostResource's form has the form action `clear` twice: show it once"]
        );
        assert_eq!(
            problems::<String>("PostResource's form", &actions[..1]),
            [format!(
                "PostResource's form's form action `clear` takes a `{}`, but the panel's user is a `{}`: take the \
                 panel's user",
                type_name::<Editor>(),
                type_name::<String>(),
            )]
        );
        assert_eq!(
            form_actions_problem(&twice.spec, "the action `publish`'s modal").unwrap(),
            "the action `publish`'s modal can't run the form actions `clear`, `clear`: only a resource's create and \
             edit forms and the form of a schema page that submits run them"
        );
        let client = Form::<Post>::new()
            .components((TextInput::new(Post::TITLE).hint_client_action(ClientAction::copy("Copy", Post::TITLE)),));
        assert!(
            form_actions_problem(&client.spec, "x").is_none(),
            "the browser runs a client action alone"
        );
    }

    #[test]
    #[should_panic(expected = "the form action `with-modal` runs on the form's state")]
    fn a_form_action_fills_its_modal_from_no_record() {
        struct WithModal;

        impl ActionName for WithModal {
            const NAME: &'static str = "with-modal";
        }

        impl FormAction<Post> for WithModal {
            type User = Editor;
            type Input = ();

            fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
                definition.fill_with(|(), _: &Editor| ())
            }

            async fn authorize(_: &Editor, _: Option<&Post>) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            async fn handle(_: &mut FormState<Post>, _: &Editor, _: ()) -> laravel::Result<ActionResult> {
                Ok(ActionResult::none())
            }
        }

        let _ = TextInput::new(Post::TITLE).suffix_action::<WithModal>();
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    struct NoteInput {
        note: String,
    }

    impl NoteInput {
        const NOTE: InputField<Self, String> = InputField::new("note");
    }

    impl Input for NoteInput {}

    impl FormValue for NoteInput {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    struct Notes;

    impl ModelColumn<NoteInput> for Notes {
        type Value = Json<Vec<NoteInput>>;

        fn name(&self) -> &'static str {
            "notes"
        }
    }

    struct AddNote;

    impl ActionName for AddNote {
        const NAME: &'static str = "add-note";
    }

    impl FormAction<Post> for AddNote {
        type User = Editor;
        type Input = NoteInput;

        fn definition(definition: ActionDefinition<(), NoteInput>) -> ActionDefinition<(), NoteInput> {
            definition.schema((TextInput::new(NoteInput::NOTE).required(),))
        }

        async fn authorize(_: &Editor, _: Option<&Post>) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(state: &mut FormState<Post>, _: &Editor, input: NoteInput) -> laravel::Result<ActionResult> {
            state.set(Post::BODY, input.note);
            Ok(ActionResult::none())
        }
    }

    #[test]
    fn a_form_action_draws_the_fields_of_its_modal() {
        let field = TextInput::new(Post::BODY).suffix_action::<AddNote>();
        let schema = serde_json::to_value(Box::new(field).into_spec().to_schema()).unwrap();
        let action = &schema["suffixActions"][0];
        assert_eq!(action["schema"][0]["name"], "note");
        assert_eq!(action["modalWidth"], "2xl");
    }

    #[test]
    fn the_modal_of_a_form_action_works_in_the_browser_alone() {
        fn problem(form: Form<NoteInput>) -> Option<String> {
            browser_problem(&form.into(), "the modal")
        }
        async fn copy(_: &mut FormState<NoteInput>, _: &Editor) -> laravel::Result<()> {
            Ok(())
        }
        fn never(_: &()) -> bool {
            false
        }

        assert_eq!(
            problem(Form::new().components((TextInput::new(NoteInput::NOTE).required(),))),
            None
        );
        let live = TextInput::new(NoteInput::NOTE).after_state_updated(copy);
        let hidden = || {
            Fieldset::new("Note")
                .visible_for(never)
                .schema((TextInput::new(NoteInput::NOTE),))
        };
        let list = Repeater::new(Notes).schema(|item| item.components((hidden(),)));
        for (form, field) in [
            (Form::new().components((live,)), "note"),
            (Form::new().components((hidden(),)), "note"),
            (Form::new().components((list,)), "notes.note"),
        ] {
            let problem = problem(form).expect("a field that asks the server");
            assert!(
                problem.starts_with(&format!("the modal can't have the fields `{field}`")),
                "{problem}"
            );
        }
        let notice = Callout::new("Ask an editor first").visible_for(never);
        assert!(
            problem(Form::new().components((notice,)))
                .expect("a notice for a policy")
                .starts_with("the modal can't show a component by a policy")
        );
    }
}
