//! Actions in forms (ACT-02): beside a field's hint, before or after its input, or in a row of
//! [`Actions`](crate::form::Actions) among the form's components.

use std::any::{Any, TypeId, type_name};
use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use laravel::auth::Access;
use serde_json::{Map, Value};

use super::definition::{self, Authorization, Denied, RecordFn};
use super::trigger::{Trigger, trigger_methods};
use super::{ActionDefinition, ActionName, ActionResult, RateLimit, assert_not_builtin};
use crate::form::state::Reach;
use crate::form::{Derive, Field, FieldAccess, Form, FormState, Operation};
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::model_column::{ModelColumn, Text};
use crate::resource::BoxFuture;
use crate::schema::{self, FormActionResult, FormTransform, RecordActionState, names};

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
///
///     fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
///         definition.label("Regenerate").icon(Icon::RefreshCw).icon_button()
///     }
///
///     async fn authorize(user: &User, member: Option<&User>) -> laravel::Result<Access> {
///         Ok(UserPolicy::manage_api_tokens(user))
///     }
///
///     async fn handle(state: &mut FormState<User>, _user: &User) -> laravel::Result<ActionResult> {
///         state.set(User::api_token, laravel::str::random(40));
///         Ok(ActionResult::none())
///     }
/// }
///
/// TextInput::new(User::api_token).suffix_action::<RegenerateApiToken>()
/// ```
///
/// A field shows it beside its hint (`hint_action`), or a text input before or after its input
/// (`prefix_action`, `suffix_action`), and `Actions::new().add::<A>()` shows it in a row among the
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

    /// How the action shows, built on `definition`. It has no modal of its own: a confirmation at
    /// most.
    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()>;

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
    fn new(label: String, transform: FormTransform) -> Self {
        Self {
            name: names::kebab(&label),
            trigger: Trigger {
                label: Some(label.into()),
                ..Trigger::default()
            },
            transform,
            model: std::marker::PhantomData,
        }
    }

    /// An action labelled `label` that sets the field of `column` from that of `from`, as `using`
    /// turns its value, as if the user had typed it: `set("Generate from title", Post::slug,
    /// Post::title, Derive::Slug)`.
    pub fn set<C, F>(label: impl Into<String>, column: C, from: F, using: Derive) -> Self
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

    /// An action labelled `label` that copies the value of `column`'s field to the clipboard.
    pub fn copy<C: ModelColumn<M>>(label: impl Into<String>, column: C) -> Self {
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
                tooltip: self.trigger.tooltip.clone(),
                ..schema::Action::default()
            },
            transform: Some(self.transform.clone()),
        }
    }
}

type AuthorizeFn = dyn for<'a> Fn(&'a (dyn Any + Send + Sync), Option<&'a (dyn Any + Send + Sync)>) -> BoxFuture<'a, Access>
    + Send
    + Sync;

type HandleFn =
    dyn for<'s> Fn(&'s mut FormState<()>, &'s (dyn Any + Send + Sync)) -> BoxFuture<'s, ActionResult> + Send + Sync;

/// An action of a form, with its types erased: a [`FormAction`] that runs on the server, or a
/// [`ClientAction`] that the browser runs alone. The form holds it where it shows: on a field, or
/// in a row of [`Actions`](crate::form::Actions).
#[derive(Clone)]
pub struct FormActionEntry {
    schema: schema::FormAction,
    /// The trigger's label, which each request words in its locale.
    label: Option<Label>,
    /// The field that shows the action, when one does.
    field: Option<&'static str>,
    /// The pages that leave the action out, as its row's layouts do.
    hidden_on: Vec<Operation>,
    server: Option<Arc<Server>>,
}

/// What a [`FormAction`] runs on the server with.
struct Server {
    visible: Option<Box<RecordFn<()>>>,
    disabled: Option<Box<RecordFn<()>>>,
    authorization: Authorization,
    rate_limit: Option<RateLimit>,
    user: TypeId,
    user_type: &'static str,
    authorize: Box<AuthorizeFn>,
    handle: Box<HandleFn>,
}

impl FormActionEntry {
    /// The action `A` in a form of `M`, shown on the field `field` when it is given.
    ///
    /// # Panics
    ///
    /// When `A` takes the name of a built-in action, or its definition has what only a record action's
    /// modal has: fields, a fill or footer actions, or key bindings.
    pub(crate) fn server<A, M>(field: Option<&'static str>) -> Self
    where
        A: FormAction<M>,
        M: Send + Sync + 'static,
    {
        assert_not_builtin::<A>(A::NAME);
        let definition = A::definition(ActionDefinition::new());
        assert!(
            definition.form.is_none()
                && definition.fill.is_none()
                && definition.footers.is_empty()
                && !definition.requires_version
                && definition.optimistic.is_none(),
            "the form action `{}` has no modal of its own: it runs on the form's state, with a confirmation at most",
            A::NAME,
        );
        let action = definition.to_schema(A::NAME);
        let label = definition.trigger_label();
        assert!(
            action.key_bindings.is_empty(),
            "the form action `{}` has no key bindings: only a page's and a table's actions have",
            A::NAME,
        );
        Self {
            schema: schema::FormAction {
                action,
                transform: None,
            },
            label,
            field,
            hidden_on: Vec::new(),
            server: Some(Arc::new(Server {
                visible: definition.visible,
                disabled: definition.disabled,
                authorization: definition.authorization,
                rate_limit: definition.rate_limit,
                user: TypeId::of::<A::User>(),
                user_type: type_name::<A::User>(),
                authorize: Box::new(|user, record| {
                    Box::pin(async move {
                        let user = user_of::<A, M>(user)?;
                        let record = record
                            .map(|record| record.downcast_ref::<M>().ok_or_else(|| laravel::abort(500)))
                            .transpose()?;
                        A::authorize(user, record).await
                    })
                }),
                handle: Box::new(|state, user| {
                    Box::pin(async move {
                        let user = user_of::<A, M>(user)?;
                        let mut typed =
                            std::mem::replace(state, FormState::new(Operation::Create, Map::new())).of::<M>();
                        let result = A::handle(&mut typed, user).await;
                        *state = typed.of();
                        result
                    })
                }),
            })),
        }
    }

    /// The client action `action`.
    pub(crate) fn client<M>(action: &ClientAction<M>) -> Self {
        Self {
            schema: action.to_schema(),
            label: action.trigger.label.clone(),
            field: None,
            hidden_on: Vec::new(),
            server: None,
        }
    }

    /// The action's wire name, such as `regenerate-api-token`.
    pub fn name(&self) -> &str {
        &self.schema.action.name
    }

    /// The action's schema, with its label in the request's locale.
    pub(crate) fn to_schema(&self) -> schema::FormAction {
        schema::FormAction {
            action: definition::localized(self.schema.action.clone(), self.label.as_ref()),
            transform: self.schema.transform.clone(),
        }
    }

    /// Leaves the action out on `operation`'s page, as the layout that holds its row does.
    pub(crate) fn hide_on(&mut self, operation: Operation) {
        if !self.hidden_on.contains(&operation) {
            self.hidden_on.push(operation);
        }
    }

    /// Whether the action runs on the server.
    pub(crate) fn runs_on_server(&self) -> bool {
        self.server.is_some()
    }

    /// Whether the page that `reach` describes shows the action: a create or edit page that shows its
    /// field, when it has one, and doesn't leave its row out.
    fn is_reached(&self, reach: &Reach<'_>) -> bool {
        let operation = reach.operation();
        operation != Operation::View
            && !self.hidden_on.contains(&operation)
            && self.field.is_none_or(|field| reach.is_shown(field))
    }

    /// What the action is for `user` on the form of `record`, as the page receives it: `None` when it
    /// is hidden, as when `authorize` denies it, unless the action shows the denial as a tooltip or a
    /// notification and the denial has a message.
    async fn state(
        &self,
        server: &Server,
        user: &(dyn Any + Send + Sync),
        record: Option<&(dyn Any + Send + Sync)>,
    ) -> laravel::Result<Option<RecordActionState>> {
        if server.visible.as_ref().is_some_and(|visible| !visible(&())) {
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
            disabled: server.disabled.as_ref().is_some_and(|disabled| disabled(&())),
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

/// `user` as the user that `A` takes. A user of another type is a server error, which the panel's
/// boot check rules out.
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

/// The actions of one form, on one page, for one user: those of `actions` that its page shows them,
/// with the fields that `fields` and `access` let them reach.
pub(crate) struct FormActions<'a> {
    actions: Vec<&'a FormActionEntry>,
    reach: Reach<'a>,
}

impl<'a> FormActions<'a> {
    /// The actions of `actions` on `operation`'s page of the form of `fields`, for the user whose
    /// `access` it is.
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

    /// What each action that runs on the server is for `user` on the form of `record`, by name, as
    /// the page receives it beside the form: the actions that it hides are left out.
    pub(crate) async fn states(
        &self,
        user: &(dyn Any + Send + Sync),
        record: Option<&(dyn Any + Send + Sync)>,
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

    /// Runs the action named `name` for `user` on `input`, the form's state as the browser sent it,
    /// on the form of `record`, once it checks that the page offers it to `user`: an action that the
    /// form hasn't, or that the page leaves out, is a `404`, and one that is hidden, disabled or
    /// denied a `403`. A run over the action's rate limit, counted under `scope`, is a `429`. It
    /// answers with what the action changed among the fields that the user may change, and its
    /// toast and redirect.
    pub(crate) async fn run<U: PanelUser>(
        &self,
        user: &U,
        record: Option<&(dyn Any + Send + Sync)>,
        name: &str,
        scope: &str,
        input: Map<String, Value>,
    ) -> laravel::Result<FormActionResult> {
        let (action, server) = self
            .actions
            .iter()
            .filter(|action| action.name() == name && action.is_reached(&self.reach))
            .find_map(|action| Some((&action.schema.action, action.server.as_deref()?)))
            .ok_or_else(|| laravel::abort(404))?;
        let erased: &(dyn Any + Send + Sync) = user;
        if server.visible.as_ref().is_some_and(|visible| !visible(&())) {
            return Err(laravel::abort(403));
        }
        (server.authorize)(erased, record).await?.authorize()?;
        if server.disabled.as_ref().is_some_and(|disabled| disabled(&())) {
            return Err(laravel::abort(403));
        }
        crate::auth::confirmation::require::<U>(action, None).await?;
        super::run::throttle(server.rate_limit.as_ref(), user, &format!("form:{scope}|{name}")).await?;
        let mut state = self.reach.state(input);
        let panel = crate::panel::current::<U>().await?;
        let (notification, redirect) = (server.handle)(&mut state, erased).await?.into_visit(&*panel)?;
        Ok(FormActionResult {
            patch: self.reach.patch(state),
            notification: notification.map(Into::into),
            redirect,
        })
    }
}

/// What keeps the actions of a form, `owner`'s, such as "PostResource's form", from booting: two
/// that run on the server under one name, which their endpoint can't tell apart, and one that takes
/// another user than the panel's, `U`.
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
                "{owner}'s form action `{}` takes a `{}`, but the panel's user is a `{}`",
                action.name(),
                server.user_type,
                type_name::<U>(),
            ));
        }
    }
    problems
}

/// Why nothing would run the server's form actions of `form`, `owner`'s, such as "the action
/// `publish`'s modal": only a resource's create and edit forms and the form of a schema page that
/// submits run them. `None` when it has none.
pub fn form_actions_problem<M: 'static>(form: &Form<M>, owner: &str) -> Option<String> {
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
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use serde_json::json;

    use super::*;
    use crate::form::{Actions, Fieldset, FormComponent, TextInput};
    use crate::model_column::fixtures::Post;
    use crate::schema::Derive;

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    struct Editor {
        is_admin: bool,
    }

    struct FillViews;

    impl ActionName for FillViews {
        const NAME: &'static str = "fill-views";
    }

    impl FormAction<Post> for FillViews {
        type User = Editor;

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

        async fn handle(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<ActionResult> {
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

        async fn handle(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<ActionResult> {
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
                .schema((TextInput::new(Post::BODY), Actions::new().add::<Clear>())),
        ))
    }

    fn states(form: &Form<Post>, access: &FieldAccess, operation: Operation, user: &Editor) -> Value {
        let fields: Vec<&Field> = form.fields().collect();
        let states = ready(FormActions::new(form.actions().collect(), &fields, access, operation).states(user, None));
        serde_json::to_value(states.unwrap()).unwrap()
    }

    #[test]
    fn a_field_shows_its_actions_where_it_places_them() {
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(
            &TextInput::new(Post::BODY)
                .hint_client_action(ClientAction::set(
                    "Generate from title",
                    Post::BODY,
                    Post::TITLE,
                    Derive::Slug,
                ))
                .prefix_client_action(ClientAction::copy("Copy", Post::BODY))
                .suffix_action::<FillViews>(),
        ))
        .unwrap();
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
            Actions::new()
                .add::<Clear>()
                .add_client(ClientAction::copy("Copy", Post::TITLE)),
        ));
        let actions: Vec<_> = twice.actions().collect();
        assert_eq!(
            problems::<Editor>("PostResource's form", &actions),
            ["PostResource's form has the form action `clear` twice: show it once"]
        );
        assert_eq!(
            problems::<String>("PostResource's form", &actions[..1]),
            [format!(
                "PostResource's form's form action `clear` takes a `{}`, but the panel's user is a `{}`",
                type_name::<Editor>(),
                type_name::<String>(),
            )]
        );
        assert_eq!(
            form_actions_problem(&twice, "the action `publish`'s modal").unwrap(),
            "the action `publish`'s modal can't run the form actions `clear`, `clear`: only a resource's create and \
             edit forms and the form of a schema page that submits run them"
        );
        let client = Form::<Post>::new()
            .components((TextInput::new(Post::TITLE).hint_client_action(ClientAction::copy("Copy", Post::TITLE)),));
        assert!(
            form_actions_problem(&client, "x").is_none(),
            "the browser runs a client action alone"
        );
    }

    #[test]
    #[should_panic(expected = "the form action `with-modal` has no modal of its own")]
    fn a_form_action_has_no_modal() {
        struct WithModal;

        impl ActionName for WithModal {
            const NAME: &'static str = "with-modal";
        }

        impl FormAction<Post> for WithModal {
            type User = Editor;

            fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
                definition.fill_with(|(), _: &Editor| ())
            }

            async fn authorize(_: &Editor, _: Option<&Post>) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            async fn handle(_: &mut FormState<Post>, _: &Editor) -> laravel::Result<ActionResult> {
                Ok(ActionResult::none())
            }
        }

        let _ = TextInput::new(Post::TITLE).suffix_action::<WithModal>();
    }
}
