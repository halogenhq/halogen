//! Server-side reactivity: a live field's `after_state_updated`, which reads and changes its form's
//! state as the browser holds it, and answers with what it changed (FRM-01).

use std::any::{Any, type_name};
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use serde::Serialize;
use serde_json::{Map, Value};

use super::{Field, FieldAccess, Form, FormValue, Operation, item_form_fields};
use crate::model_column::ModelColumn;
use crate::resource::BoxFuture;
use crate::schema::{FieldPatch, FormStatePatch, SelectOption};
use crate::table::option_text;
use crate::testing::IntoInput;

/// The state of a form of the model `M` as the browser holds it when one of its live fields
/// changes, which the field's [`after_state_updated`](crate::form::TextInput::after_state_updated)
/// reads and changes: the values of the fields that the user may see, typed by their columns, and
/// how the page shows each field.
///
/// What the hook changes is what the page shows: the save validates by the fields' own rules and
/// expressions, which the server evaluates again. A field that a save must leave out or require
/// takes `visible_when`, `disabled_when` or `required_when`, and a hook sets the values that the
/// expressions read.
pub struct FormState<M> {
    operation: Operation,
    values: Map<String, Value>,
    patch: FormStatePatch,
    model: PhantomData<fn() -> M>,
}

impl<M> FormState<M> {
    pub(crate) fn new(operation: Operation, values: Map<String, Value>) -> Self {
        Self {
            operation,
            values,
            patch: FormStatePatch::default(),
            model: PhantomData,
        }
    }

    /// The page the form is on: the create page or the edit page.
    pub fn operation(&self) -> Operation {
        self.operation
    }

    /// The value of `column`'s field, as its field writes it, after what the hook set. `None` when
    /// the state has no value for it that the column takes, such as a field the user may not see:
    /// an `Option` column's empty value is `Some(None)`.
    pub fn get<C>(&self, column: C) -> Option<<C::Value as FormValue>::Input>
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        <C::Value as FormValue>::decode(self.values.get(column.name())?.clone())
    }

    /// Sets the value of `column`'s field, of the type its field writes, as in
    /// `set(Meetup::capacity, 120)`. The page shows it as if the user had entered it.
    pub fn set<C>(&mut self, column: C, value: impl IntoInput<<C::Value as FormValue>::Input>)
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        let value = <C::Value as FormValue>::encode(value.into_input());
        self.values.insert(column.name().to_owned(), value.clone());
        self.patch.state.insert(column.name().to_owned(), value);
    }

    /// Replaces the options that `column`'s select offers with `(value, label)` pairs, as
    /// [`Select::options`](crate::form::Select::options) takes them. The save still checks the
    /// choice against the select's own options, so these narrow them.
    ///
    /// # Errors
    ///
    /// A server error when an option's value doesn't serialize to text or a number.
    pub fn set_options<C, O, L>(&mut self, column: C, options: impl IntoIterator<Item = (O, L)>) -> laravel::Result<()>
    where
        C: ModelColumn<M>,
        O: Serialize,
        L: Into<String>,
    {
        let name = column.name();
        let options = options
            .into_iter()
            .map(|(value, label)| {
                let value = option_text(&serde_json::to_value(value)?).ok_or_else(|| {
                    laravel::abort_with(
                        500,
                        format!("an option of the `{name}` select must serialize to a string or a number"),
                    )
                })?;
                Ok(SelectOption::new(value, label))
            })
            .collect::<laravel::Result<_>>()?;
        self.field(name).options = Some(options);
        Ok(())
    }

    /// Hides `column`'s field from the page, or shows it again, whatever its schema says. Its
    /// expressions still hide it while they hold.
    pub fn set_hidden<C: ModelColumn<M>>(&mut self, column: C, hidden: bool) {
        self.field(column.name()).hidden = Some(hidden);
    }

    /// Shows `column`'s field required on the page, or not. Its rules and expressions still require
    /// it on the save.
    pub fn set_required<C: ModelColumn<M>>(&mut self, column: C, required: bool) {
        self.field(column.name()).required = Some(required);
    }

    /// Shows `column`'s field disabled on the page, or not, so that it submits nothing while
    /// disabled. Its schema and expressions still disable it.
    pub fn set_disabled<C: ModelColumn<M>>(&mut self, column: C, disabled: bool) {
        self.field(column.name()).disabled = Some(disabled);
    }

    fn field(&mut self, name: &str) -> &mut FieldPatch {
        self.patch.fields.entry(name.to_owned()).or_default()
    }

    /// The same state, of the model `N`, to hand it across an erased hook.
    pub(crate) fn of<N>(self) -> FormState<N> {
        FormState {
            operation: self.operation,
            values: self.values,
            patch: self.patch,
            model: PhantomData,
        }
    }
}

impl<M> fmt::Debug for FormState<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FormState")
            .field("operation", &self.operation)
            .field("values", &self.values)
            .field("patch", &self.patch)
            .finish()
    }
}

/// A field's [`after_state_updated`](crate::form::TextInput::after_state_updated) hook: an
/// `async fn`, or an async closure, that takes the form's state and the user, whose future is `Send`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an `after_state_updated` hook of a `FormState<{M}>` for a `{U}`",
    label = "expected an async closure or function that takes `&mut FormState<{M}>` and `&{U}`",
    note = "write it as `async |state: &mut FormState<{M}>, user: &{U}| {{ .. }}`, or as an `async fn` of those \
            arguments, returning `laravel::Result<()>`; its future must be `Send`"
)]
pub trait StateUpdated<'s, M: 's, U: 's>: Fn(&'s mut FormState<M>, &'s U) -> Self::Future {
    /// The hook's future.
    type Future: Future<Output = laravel::Result<()>> + Send + 's;
}

impl<'s, M: 's, U: 's, F, Fut> StateUpdated<'s, M, U> for F
where
    F: Fn(&'s mut FormState<M>, &'s U) -> Fut,
    Fut: Future<Output = laravel::Result<()>> + Send + 's,
{
    type Future = Fut;
}

type HookFn = dyn for<'s> Fn(&'s mut FormState<()>, &'s (dyn Any + Send + Sync)) -> BoxFuture<'s, ()> + Send + Sync;

/// A field's `after_state_updated` or a wizard step's `after_validation`, with the form's model and
/// the user's type erased: a user of another type than the one it takes is a server error.
#[derive(Clone)]
pub(crate) struct StateHook(Arc<HookFn>);

impl StateHook {
    /// `hook`, which `owner` names in its error, such as "the `title` field's `after_state_updated`".
    pub(crate) fn new<M, U, F>(owner: String, hook: F) -> Self
    where
        M: 'static,
        U: Send + Sync + 'static,
        F: for<'s> StateUpdated<'s, M, U> + Send + Sync + 'static,
    {
        let hook = Arc::new(hook);
        let owner: Arc<str> = owner.into();
        Self(Arc::new(move |state, user| {
            let (hook, owner) = (Arc::clone(&hook), Arc::clone(&owner));
            Box::pin(async move {
                let user = user.downcast_ref::<U>().ok_or_else(|| {
                    laravel::abort_with(
                        500,
                        format!("{owner} takes a `{}`, not the panel's user", type_name::<U>()),
                    )
                })?;
                let mut typed = std::mem::replace(state, FormState::new(Operation::Create, Map::new())).of::<M>();
                let updated = hook(&mut typed, user).await;
                *state = typed.of();
                updated
            })
        }))
    }
}

impl StateHook {
    /// Runs the hook on `state` for `user`.
    pub(crate) async fn run(&self, state: &mut FormState<()>, user: &(dyn Any + Send + Sync)) -> laravel::Result<()> {
        (self.0)(state, user).await
    }
}

impl fmt::Debug for StateHook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StateHook")
    }
}

/// What one user may read and change of a form's state on one page: the fields that its page shows
/// them, and of those, the ones that they may change there. A live field's hook and a form action
/// read the state and answer through it.
pub(crate) struct Reach<'a> {
    fields: &'a [&'a Field],
    access: &'a FieldAccess,
    operation: Operation,
}

impl<'a> Reach<'a> {
    /// What the user whose `access` it is reaches of `fields` on `operation`'s page.
    pub(crate) fn new(fields: &'a [&'a Field], access: &'a FieldAccess, operation: Operation) -> Self {
        Self {
            fields,
            access,
            operation,
        }
    }

    /// The page the form is on.
    pub(crate) fn operation(&self) -> Operation {
        self.operation
    }

    /// Whether the page shows the user the field `name`.
    pub(crate) fn is_shown(&self, name: &str) -> bool {
        !self.access.is_hidden(name)
            && self
                .fields
                .iter()
                .any(|field| field.name() == name && !field.is_hidden_on(self.operation))
    }

    /// Whether the user may change the field `name` on the page.
    pub(crate) fn is_writable(&self, name: &str) -> bool {
        !self.access.is_locked(name)
            && self
                .fields
                .iter()
                .any(|field| field.name() == name && field.is_writable_on(self.operation))
    }

    /// The state that `input`, the form's state as the browser sent it, gives the user: the values of
    /// the fields that the page shows them.
    pub(crate) fn state(&self, input: Map<String, Value>) -> FormState<()> {
        let values = input.into_iter().filter(|(name, _)| self.is_shown(name)).collect();
        FormState::new(self.operation, values)
    }

    /// What the page receives of what `state` changed: the values set in the fields that the user may
    /// change, and the changes of how it shows those that it shows them.
    pub(crate) fn patch(&self, state: FormState<()>) -> FormStatePatch {
        let mut patch = state.patch;
        patch.state.retain(|name, _| self.is_writable(name));
        patch.fields.retain(|name, _| self.is_shown(name));
        patch
    }
}

/// What the `after_state_updated` of the field `field`, one of `fields`, makes of `input`, the
/// state of their form on `operation`'s page as the browser sent it when the field changed, for
/// `user`, who may do what `access` says with the fields: the values that it set among the fields
/// that the user may change there, and what it changed of how the page shows those that they may see.
/// The hook reads only the values of the fields that the user may see there.
///
/// `field` is a field's name, or the path of a field of an item of a list, as `speakers.1.name` or a
/// builder's block's `sections.2.data.post_id`, whose hook reads and sets the item's own fields, by
/// what the user may do with them, and whose patch is keyed by their paths.
///
/// # Errors
///
/// A `404` when the page doesn't show the field, or the item that holds it, or it has no
/// `after_state_updated`, a `403` when the user may not change it, or the list that holds it, and
/// the hook's own errors.
pub(crate) async fn update_state(
    fields: &[&Field],
    access: &FieldAccess,
    operation: Operation,
    field: &str,
    input: Map<String, Value>,
    user: &(dyn Any + Send + Sync),
) -> laravel::Result<FormStatePatch> {
    update_in(fields, access, operation, field, input, user, false).await
}

/// [`update_state`] within a form whose fields the user may not change at all when `locked`, as the
/// items of a list that they may not change.
fn update_in<'a>(
    fields: &'a [&'a Field],
    access: &'a FieldAccess,
    operation: Operation,
    field: &'a str,
    input: Map<String, Value>,
    user: &'a (dyn Any + Send + Sync),
    locked: bool,
) -> BoxFuture<'a, FormStatePatch> {
    Box::pin(async move {
        let reach = Reach::new(fields, access, operation);
        let shown = |name: &str| {
            fields
                .iter()
                .find(|candidate| candidate.name() == name)
                .filter(|_| reach.is_shown(name))
                .copied()
                .ok_or_else(|| laravel::abort(404))
        };
        let Some((list, path)) = field.split_once('.') else {
            let hook = shown(field)?.state_hook().ok_or_else(|| laravel::abort(404))?;
            if locked || !reach.is_writable(field) {
                return Err(laravel::abort(403));
            }
            let mut state = reach.state(input);
            hook.run(&mut state, user).await?;
            return Ok(reach.patch(state));
        };
        let items = shown(list)?.items().ok_or_else(|| laravel::abort(404))?;
        let value = input.get(list).ok_or_else(|| laravel::abort(404))?;
        let (item, name) = items
            .item_at(list, value, path, access)
            .ok_or_else(|| laravel::abort(404))?;
        let item_fields = item.form.fields();
        let locked = locked || !reach.is_writable(list);
        let patch = update_in(
            &item_fields,
            item.access,
            operation,
            name,
            item.values.clone(),
            user,
            locked,
        )
        .await?;
        Ok(within(&item.path, patch))
    })
}

/// `patch`, the patch of an item's fields, keyed by their paths in the form, under `path`, the path
/// of the item's values, as `sections.2.data`.
fn within(path: &str, patch: FormStatePatch) -> FormStatePatch {
    FormStatePatch {
        state: patch
            .state
            .into_iter()
            .map(|(name, value)| (format!("{path}.{name}"), value))
            .collect(),
        fields: patch
            .fields
            .into_iter()
            .map(|(name, field)| (format!("{path}.{name}"), field))
            .collect(),
    }
}

/// Runs the `after_state_hydrated` and `format_state` hooks of each extra input of `fields` on its
/// value in `record`, which the resource's `mutate_before_fill` sets after the record's own
/// columns were hydrated.
///
/// # Errors
///
/// A `500` when a hook can't read its field's value.
pub(crate) fn hydrate_extra_inputs(fields: &[&Field], record: &mut Value) -> laravel::Result<()> {
    let Value::Object(values) = record else {
        return Ok(());
    };
    for field in fields.iter().filter(|field| field.is_extra_input()) {
        if let Some(value) = values.get_mut(field.name()) {
            *value = field.hydrate_state(value.take())?;
        }
    }
    Ok(())
}

/// The paths of the live fields among `fields`, a form's, and of those of its lists' items, as
/// `title` or `sections.story.post_id`: the fields with an `after_state_updated`.
pub(crate) fn live_fields<'a>(fields: impl IntoIterator<Item = &'a Field>) -> Vec<String> {
    let fields: Vec<&Field> = fields.into_iter().collect();
    fields
        .iter()
        .map(|field| (field.name().to_owned(), *field))
        .chain(item_form_fields(fields.iter().copied()))
        .filter(|(_, field)| field.state_hook().is_some())
        .map(|(path, _)| path)
        .collect()
}

/// Why nothing would run the `after_state_updated` of the fields of `form`, `owner`'s, such as
/// "the record page `seo`'s form", or of its lists' items: only a resource's forms, a schema page's
/// and a relation manager's send their state. `None` when no field of the form has one.
pub(crate) fn live_fields_problem<M: 'static>(form: &Form<M>, owner: &str) -> Option<String> {
    let names: Vec<String> = live_fields(form.fields())
        .into_iter()
        .map(|path| format!("`{path}`"))
        .collect();
    (!names.is_empty()).then(|| {
        format!(
            "{owner} can't run the `after_state_updated` of {}: only the forms of a resource, a schema page and a \
             relation manager send their state",
            names.join(", ")
        )
    })
}

/// Why nothing would run the `after_validation` of the steps of `form`'s wizard, `owner`'s: only the
/// forms of a resource, a relation manager, a schema page with a submit and an action's modal run
/// it, on the Precognition request of their save, submit or run. `None` when no step of the form
/// has one.
pub(crate) fn after_validation_problem<M: 'static>(form: &Form<M>, owner: &str) -> Option<String> {
    let steps: Vec<String> = form
        .steps()
        .filter(|step| step.after_validation_hook().is_some())
        .map(|step| format!("`{}`", step.label()))
        .collect();
    (!steps.is_empty()).then(|| {
        format!(
            "{owner} can't run the `after_validation` of the step {}: only the forms of a resource, a relation \
             manager, a schema page with a submit and an action's modal run it",
            steps.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use serde_json::json;

    use laravel::db::Json;
    use serde::Deserialize;

    use super::*;
    use crate::action::input::decode_input;
    use crate::action::{Input, InputField};
    use crate::form::{FormComponent, Repeater, Select, Step, TextInput, Toggle, Wizard};
    use crate::model_column::fixtures::Post;

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(map) = value else { unreachable!() };
        map
    }

    struct Editor;

    async fn fill_views(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<()> {
        let title = state.get(Post::TITLE).unwrap_or_default();
        let views = state.get(Post::VIEWS).unwrap_or_default();
        state.set(Post::VIEWS, views + i32::try_from(title.len()).unwrap());
        state.set(Post::BODY, "leaked");
        state.set_hidden(Post::PUBLISHED, true);
        state.set_required(Post::BODY, true);
        state.set_options(Post::ID, [(1, "One"), (2, "Two")])?;
        Ok(())
    }

    fn form() -> Form<Post> {
        Form::new().components((
            TextInput::new(Post::TITLE).after_state_updated(fill_views),
            TextInput::new(Post::VIEWS),
            TextInput::new(Post::BODY).read_only(),
            Select::new(Post::ID).options([(1, "One"), (2, "Two"), (3, "Three")]),
            Toggle::new(Post::PUBLISHED).live_on_blur(),
        ))
    }

    fn update(form: &Form<Post>, access: &FieldAccess, field: &str, input: Value) -> laravel::Result<FormStatePatch> {
        let fields: Vec<&Field> = form.fields().collect();
        ready(update_state(
            &fields,
            access,
            Operation::Create,
            field,
            object(input),
            &Editor,
        ))
    }

    #[test]
    fn a_live_field_says_when_it_sends_the_state() {
        let form = form();
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(schema["components"][0]["live"], json!({}));
        assert!(
            schema["components"][4].get("live").is_none(),
            "a field without a hook has nothing to send"
        );
        let debounced = TextInput::new(Post::TITLE)
            .live_debounced(std::time::Duration::from_millis(500))
            .after_state_updated(fill_views);
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&debounced)).unwrap()["live"],
            json!({ "debounce": 500 })
        );
    }

    #[test]
    fn the_hook_answers_with_what_the_user_may_see_and_change() {
        let form = form();
        let input = json!({ "title": "Hello", "views": "2", "unknown": true });
        let patch = update(&form, &FieldAccess::default(), "title", input).unwrap();
        assert_eq!(
            serde_json::to_value(&patch).unwrap(),
            json!({
                "state": { "views": 7 },
                "fields": {
                    "body": { "required": true },
                    "published": { "hidden": true },
                    "id": { "options": [{ "value": "1", "label": "One" }, { "value": "2", "label": "Two" }] },
                },
            }),
            "a read-only field's value can't change"
        );

        let access = FieldAccess {
            hidden: vec!["views", "published"],
            ..FieldAccess::default()
        };
        let patch = update(&form, &access, "title", json!({ "title": "Hello", "views": 2 })).unwrap();
        assert!(
            patch.state.is_empty() && !patch.fields.contains_key("published"),
            "a field hidden from the user is neither read, set nor shown"
        );
    }

    #[test]
    fn a_field_without_a_hook_or_that_the_user_may_not_change_is_refused() {
        let form = form();
        let access = FieldAccess::default();
        assert_eq!(update(&form, &access, "views", json!({})).unwrap_err().status(), 404);
        assert_eq!(update(&form, &access, "missing", json!({})).unwrap_err().status(), 404);
        let locked =
            Form::<Post>::new().components((TextInput::new(Post::TITLE).read_only().after_state_updated(fill_views),));
        assert_eq!(update(&locked, &access, "title", json!({})).unwrap_err().status(), 403);
    }

    #[test]
    fn a_hook_of_another_user_type_is_a_server_error() {
        let form = form();
        let fields: Vec<&Field> = form.fields().collect();
        let other = ready(update_state(
            &fields,
            &FieldAccess::default(),
            Operation::Create,
            "title",
            Map::new(),
            &"guest",
        ));
        assert_eq!(other.unwrap_err().status(), 500);
    }

    #[test]
    fn a_form_that_sends_no_state_names_its_live_fields() {
        assert_eq!(
            live_fields_problem(&form(), "the record page `seo`'s form").unwrap(),
            "the record page `seo`'s form can't run the `after_state_updated` of `title`: only the forms of a \
             resource, a schema page and a relation manager send their state"
        );
        assert_eq!(
            live_fields_problem(&agenda(), "the record page `seo`'s form").unwrap(),
            "the record page `seo`'s form can't run the `after_state_updated` of `speakers.name`: only the forms of a \
             resource, a schema page and a relation manager send their state",
            "a live field of a list's items is named by its path"
        );
        assert!(live_fields_problem(&Form::<Post>::new().components((TextInput::new(Post::TITLE),)), "x").is_none());
    }

    /// A speaker of a talk, as `#[derive(halogen::Input)]` would make it an item.
    #[derive(Debug, Serialize, Deserialize)]
    struct Speaker {
        name: String,
        #[serde(default)]
        role: Option<String>,
        #[serde(default)]
        bio: Option<String>,
    }

    impl Speaker {
        const NAME: InputField<Self, String> = InputField::new("name");
        const ROLE: InputField<Self, Option<String>> = InputField::new("role");
        const BIO: InputField<Self, Option<String>> = InputField::new("bio");
    }

    impl Input for Speaker {
        fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
            decode_input(values, &[])
        }
    }

    impl FormValue for Speaker {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    /// `Post::speakers`, a JSON list of speakers.
    struct Speakers;

    impl ModelColumn<Post> for Speakers {
        type Value = Json<Vec<Speaker>>;

        fn name(&self) -> &'static str {
            "speakers"
        }
    }

    async fn fill_role(state: &mut FormState<Speaker>, _: &Editor) -> laravel::Result<()> {
        let name = state.get(Speaker::NAME).unwrap_or_default();
        state.set(Speaker::ROLE, Some(format!("{name} speaks")));
        state.set(Speaker::BIO, Some("leaked".to_owned()));
        state.set_hidden(Speaker::BIO, true);
        Ok(())
    }

    fn agenda() -> Form<Post> {
        Form::new().components((
            TextInput::new(Post::TITLE),
            Repeater::new(Speakers).schema(|item| {
                item.components((
                    TextInput::new(Speaker::NAME).after_state_updated(fill_role),
                    TextInput::new(Speaker::ROLE),
                    TextInput::new(Speaker::BIO).read_only(),
                ))
            }),
        ))
    }

    fn speakers() -> Value {
        json!({
            "title": "Rust meetup",
            "speakers": [{ "name": "Ada" }, { "name": "Grace", "role": "host" }],
        })
    }

    #[test]
    fn an_items_hook_reads_and_sets_the_items_own_fields_by_their_paths() {
        let form = agenda();
        let patch = update(&form, &FieldAccess::default(), "speakers.1.name", speakers()).unwrap();
        assert_eq!(
            serde_json::to_value(&patch).unwrap(),
            json!({
                "state": { "speakers.1.role": "Grace speaks" },
                "fields": { "speakers.1.bio": { "hidden": true } },
            }),
            "the item's read-only field keeps its value, and the patch is keyed by the item's path"
        );
    }

    #[test]
    fn an_items_field_is_refused_as_a_forms_own() {
        let form = agenda();
        let access = FieldAccess::default();
        for missing in [
            "speakers.5.name",
            "speakers.x.name",
            "speakers.1.role",
            "speakers.1",
            "title.0.name",
        ] {
            assert_eq!(
                update(&form, &access, missing, speakers()).unwrap_err().status(),
                404,
                "{missing}"
            );
        }
        let hidden = FieldAccess::hiding_item_fields(&["speakers"], &["name"]);
        assert_eq!(
            update(&form, &hidden, "speakers.1.name", speakers())
                .unwrap_err()
                .status(),
            404,
            "a field hidden from the user within the items"
        );
        let locked = Form::<Post>::new().components((Repeater::new(Speakers)
            .read_only()
            .schema(|item| item.components((TextInput::new(Speaker::NAME).after_state_updated(fill_role),))),));
        assert_eq!(
            update(&locked, &access, "speakers.0.name", speakers())
                .unwrap_err()
                .status(),
            403,
            "an item of a list that the user may not change"
        );
    }

    #[test]
    fn a_form_that_sends_no_state_names_its_steps_after_validation() {
        let wizard = Wizard::new().step(
            Step::new("Write")
                .schema((TextInput::new(Post::TITLE),))
                .after_validation(fill_views),
        );
        assert_eq!(
            after_validation_problem(&Form::<Post>::new().components((wizard,)), "the page `settings`'s form").unwrap(),
            "the page `settings`'s form can't run the `after_validation` of the step `Write`: only the forms of a \
             resource, a relation manager, a schema page with a submit and an action's modal run it"
        );
    }
}
