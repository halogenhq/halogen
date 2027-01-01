use std::collections::HashSet;
use std::fmt;
use std::marker::PhantomData;

use serde_json::{Map, Value};

use super::field::FieldAbility;
use super::layouts::hide_within;
use super::rules::SchemaError;
use super::{Expression, Field, FieldAccess, FormSpec, FormValue, IntoInput, Operation, Wording};
use crate::IntoAbility;
use crate::action::in_words;
use crate::i18n::Label;
use crate::model_column::ModelColumn;
use crate::schema::{self, Visibility};

/// A button beside a form's own save, which saves the form with some of its fields set, such as
/// Publish:
///
/// ```ignore
/// Form::new()
///     .components((TextInput::new(Article::title), Select::new(Article::status).enum_options()))
///     .save_buttons([SaveButton::new("publish").set(Article::status, Status::Published)])
/// ```
///
/// The server sets the values, under each field's own rules and access. A user who may not change
/// one of the fields gets no button, nor does one whose form holds the values already.
pub struct SaveButton<M> {
    spec: SaveButtonSpec,
    model: PhantomData<fn() -> M>,
}

impl<M> fmt::Debug for SaveButton<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.spec.fmt(formatter)
    }
}

impl<M> SaveButton<M> {
    /// A button that a save's `_button` query names `name`. Its label is the words of the name, as
    /// "Publish" for `publish`, unless it has a [`label`](Self::label).
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            spec: SaveButtonSpec {
                name: name.into(),
                label: None,
                values: Map::new(),
                visibility: Visibility::default(),
                visible_for: None,
            },
            model: PhantomData,
        }
    }

    /// Sets what the button says.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.spec.label = Some(label.into());
        self
    }

    /// Gives `column`'s field `value` as the button saves the form. Call it once for each field.
    pub fn set<C>(mut self, column: C, value: impl IntoInput<<C::Value as FormValue>::Input>) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        let value = <C::Value as FormValue>::encode(value.into_input());
        self.spec.values.insert(column.name().to_owned(), value);
        self
    }

    /// Offers the button only to the users that `ability` allows, a `#[policy]` method without a
    /// record such as `ArticlePolicy::publish`, as a field's
    /// [`visible_for`](crate::form::TextInput::visible_for) does.
    pub fn visible_for<U, Mk>(mut self, ability: impl IntoAbility<U, (), Mk>) -> Self
    where
        U: Send + Sync + 'static,
    {
        self.spec.visible_for = Some(FieldAbility::new(ability));
        self
    }

    /// Leaves the button out of the create or the edit page.
    pub fn hidden_on(mut self, operation: Operation) -> Self {
        self.spec.hide(&Visibility {
            hidden_on: vec![operation],
            ..Visibility::default()
        });
        self
    }

    /// Offers the button only while `expression` holds over the form as it stands, before the button
    /// sets its values. Each call adds an expression that must hold.
    pub fn visible_when(mut self, expression: Expression<M>) -> Self {
        self.spec.hide(&Visibility {
            visible_when: Some(expression.into()),
            ..Visibility::default()
        });
        self
    }

    /// Hides the button while `expression` holds over the form as it stands. Each call adds an
    /// expression that hides it.
    pub fn hidden_when(mut self, expression: Expression<M>) -> Self {
        self.spec.hide(&Visibility {
            hidden_when: Some(expression.into()),
            ..Visibility::default()
        });
        self
    }

    pub(crate) fn into_spec(self) -> SaveButtonSpec {
        self.spec
    }
}

#[derive(Debug, Clone)]
pub(crate) struct SaveButtonSpec {
    name: String,
    label: Option<Label>,
    values: Map<String, Value>,
    visibility: Visibility,
    visible_for: Option<FieldAbility>,
}

impl SaveButtonSpec {
    fn hide(&mut self, visibility: &Visibility) {
        let own = &mut self.visibility;
        hide_within(
            &mut own.hidden_on,
            &mut own.visible_when,
            &mut own.hidden_when,
            visibility,
        );
    }

    pub(crate) fn visible_ability(&self) -> Option<&FieldAbility> {
        self.visible_for.as_ref()
    }

    // The user may use the button, and change each field that it sets.
    fn is_offered(&self, access: &FieldAccess) -> bool {
        !self
            .visible_for
            .as_ref()
            .is_some_and(|ability| access.is_denied(ability))
            && !self.values.keys().any(|name| access.is_locked(name))
    }

    fn shows_on(&self, operation: Operation, values: &Map<String, Value>) -> bool {
        let Visibility {
            hidden_on,
            visible_when,
            hidden_when,
        } = &self.visibility;
        !hidden_on.contains(&operation)
            && visible_when.as_ref().is_none_or(|expr| expr.evaluate(values))
            && !hidden_when.as_ref().is_some_and(|expr| expr.evaluate(values))
    }

    // As the fields submit them.
    fn values(&self, form: &FormSpec) -> laravel::Result<Map<String, Value>> {
        let mut values = Map::new();
        for (name, value) in &self.values {
            let field = form.saved_field(name).ok_or_else(|| laravel::abort(500))?;
            values.insert(name.clone(), field.hydrate_state(value.clone())?);
        }
        Ok(values)
    }

    pub(crate) fn to_schema(&self, form: &FormSpec, access: &FieldAccess) -> Option<schema::SaveButton> {
        if !self.is_offered(access) {
            return None;
        }
        Some(schema::SaveButton {
            name: self.name.clone(),
            label: self.label.clone().unwrap_or_else(|| in_words(&self.name).into()).text(),
            values: self.values(form).ok()?,
            visibility: self.visibility.clone(),
        })
    }

    fn problem(&self, form: &FormSpec) -> Option<String> {
        if self.values.is_empty() {
            return Some("sets nothing, as the form's own save does: give it a field with `set`".to_owned());
        }
        for name in self.values.keys() {
            let Some(field) = form.saved_field(name) else {
                return Some(if form.fields().any(|field| field.name() == name) {
                    format!("sets `{name}`, which no page of the form writes")
                } else {
                    format!("sets `{name}`, which the form has no field for: add one, such as a `Hidden`")
                });
            };
            let is_whole = field.is_password()
                || field.is_current_password()
                || field.holds_secret()
                || field.is_translatable()
                || field.is_file_upload()
                || field.items().is_some()
                || field.related_value().is_some();
            if is_whole {
                return Some(format!(
                    "sets `{name}`: it sets no password, file, list of items or translatable field"
                ));
            }
        }
        self.values(form).err().map(|error| error.to_string())
    }
}

impl FormSpec {
    // Of two fields on one column, the first that a save writes.
    fn saved_field(&self, name: &str) -> Option<&Field> {
        self.fields().find(|field| {
            field.name() == name && (field.is_writable_on(Operation::Create) || field.is_writable_on(Operation::Edit))
        })
    }

    pub(crate) fn save_button(&self, name: &str) -> Option<&SaveButtonSpec> {
        self.save_buttons.iter().find(|button| button.name == name)
    }

    pub(crate) fn check_save_buttons(&self) -> Result<(), SchemaError> {
        let mut names = HashSet::new();
        for button in &self.save_buttons {
            let problem = if button.name.trim().is_empty() {
                Some("has no name".to_owned())
            } else if names.insert(&button.name) {
                button.problem(self)
            } else {
                Some("has the name of another: give each one its own".to_owned())
            };
            if let Some(problem) = problem {
                return Err(SchemaError::SaveButton {
                    button: button.name.clone(),
                    problem,
                });
            }
        }
        Ok(())
    }

    /// Puts what `button` sets over what the user gave in `input`, and returns the fields that stay
    /// open: a field that these values disable still writes what the user gave it while it was open.
    ///
    /// # Errors
    ///
    /// A `403` for a button that the page doesn't offer: one that the user may not use, that its
    /// conditions hide, or whose own fields its values hide or disable.
    pub(crate) fn press(
        &self,
        button: &SaveButtonSpec,
        operation: Operation,
        input: &mut Map<String, Value>,
        record: Option<&Map<String, Value>>,
        access: &FieldAccess,
        wording: &Wording,
    ) -> laravel::Result<HashSet<&'static str>> {
        let (states, mut values) = self.states(operation, input, record, access, &[], &HashSet::new(), wording)?;
        values.retain(|name, _| !states.is_excluded(name));
        let values = super::translatable::expression_values(self.fields(), &values).unwrap_or(values);
        laravel::abort_unless(button.is_offered(access) && button.shows_on(operation, &values), 403)?;
        let open: HashSet<&'static str> = self
            .fields()
            .map(Field::name)
            .filter(|name| !states.is_excluded(name) && !button.values.contains_key(*name))
            .collect();
        input.extend(button.values(self)?);
        let (states, values) = self.states(operation, input, record, access, &[], &open, wording)?;
        let is_open = |name: &String| values.contains_key(name) && !states.is_excluded(name);
        laravel::abort_unless(
            button.values.keys().all(is_open)
                && button.values.keys().all(|name| {
                    self.fields()
                        .any(|field| field.name() == name && field.is_writable_on(operation))
                }),
            403,
        )?;
        Ok(open)
    }
}

/// Why nothing would save with the save buttons of `form`, `owner`'s, such as "the action
/// `publish`'s modal": only the form of a resource or of a relation manager saves a record with
/// them. `None` when it has none.
pub fn save_buttons_problem(form: &FormSpec, owner: &str) -> Option<String> {
    let names: Vec<String> = form
        .save_buttons
        .iter()
        .map(|button| format!("`{}`", button.name))
        .collect();
    (!names.is_empty()).then(|| {
        format!(
            "{owner} can't have the save buttons {}: only the form of a resource or of a relation manager saves a \
             record with them, so remove them",
            names.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use laravel::validation::{Rule, Rules};
    use serde_json::json;

    use super::*;
    use crate::form::{Form, FormInput, TextInput, Toggle, field};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;
    use crate::resource::{Write, WriteKind};

    struct Editor {
        publishes: bool,
    }

    fn publishes(editor: &Editor) -> bool {
        editor.publishes
    }

    fn form() -> Form<Post> {
        Form::new()
            .components((
                TextInput::new(Post::TITLE).required(),
                TextInput::new(Post::BODY).disabled_when(field(Post::PUBLISHED).is_true()),
                TextInput::new(Post::VIEWS),
                Toggle::new(Post::PUBLISHED),
            ))
            .save_buttons([
                SaveButton::new("mark-read")
                    .set(Post::VIEWS, 1)
                    .hidden_on(Operation::Create)
                    .visible_when(field(Post::VIEWS).eq(0)),
                SaveButton::new("publish")
                    .label("Put it out")
                    .set(Post::PUBLISHED, true)
                    .visible_for(publishes),
                SaveButton::new("retire")
                    .set(Post::PUBLISHED, true)
                    .set(Post::BODY, None::<String>),
            ])
    }

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(map) = value else { unreachable!() };
        map
    }

    fn save(button: &str, operation: Operation, editor: &Editor, input: Value) -> Result<Value, u16> {
        let record = object(json!({ "title": "A", "body": null, "views": 0, "published": false }));
        let write = Write::unversioned(WriteKind::Form, object(input)).by(Some(button.to_owned()));
        ready(FormInput::validate(
            &form().spec,
            operation,
            editor,
            write,
            (operation == Operation::Edit).then_some(&record),
            Rules::new(),
            &[],
            |_| -> Rule { unreachable!("no field is unique") },
        ))
        .map(|input| Value::Object(input.into_values()))
        .map_err(|error| error.status().as_u16())
    }

    #[test]
    fn a_button_holds_what_it_sets_as_the_fields_submit_it() {
        let shown = |editor: &Editor| {
            let (schema, _) = ready(form().spec.schema_for(editor)).unwrap();
            serde_json::to_value(schema.save_buttons).unwrap()
        };
        assert_eq!(
            shown(&Editor { publishes: true }),
            json!([
                {
                    "name": "mark-read",
                    "label": "Mark read",
                    "values": { "views": 1 },
                    "hiddenOn": ["create"],
                    "visibleWhen": { "op": "eq", "field": "views", "value": 0 },
                },
                { "name": "publish", "label": "Put it out", "values": { "published": true } },
                { "name": "retire", "label": "Retire", "values": { "published": true, "body": null } },
            ])
        );
        assert_eq!(shown(&Editor { publishes: false }).as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_save_takes_the_values_of_its_button() {
        let editor = Editor { publishes: true };
        let input = json!({ "title": "B", "body": "Typed", "views": 0, "published": false });
        assert_eq!(
            save("publish", Operation::Edit, &editor, input.clone()),
            Ok(json!({ "title": "B", "body": "Typed", "views": 0, "published": true })),
            "the field that the button disables keeps what the user typed"
        );
        assert_eq!(
            save("publish", Operation::Create, &editor, json!({ "title": "" })),
            Err(422),
            "the rules hold"
        );
        assert_eq!(save("archive", Operation::Edit, &editor, input.clone()), Err(404));
        assert_eq!(
            save("publish", Operation::Edit, &Editor { publishes: false }, input.clone()),
            Err(403)
        );
        assert_eq!(save("mark-read", Operation::Create, &editor, input.clone()), Err(403));
        assert_eq!(
            save("retire", Operation::Edit, &editor, input),
            Err(403),
            "its own values disable a field that it sets"
        );
        let read = json!({ "title": "B", "views": 3 });
        assert_eq!(save("mark-read", Operation::Edit, &editor, read), Err(403));
    }

    #[test]
    fn a_button_that_cant_save_is_a_problem_at_boot() {
        let problem = |button: SaveButton<Post>| {
            let form = Form::<Post>::new().components((
                Toggle::new(Post::PUBLISHED),
                TextInput::new(Post::TITLE).read_only(),
                TextInput::new(Post::SECRET).password(),
            ));
            let checked = form.save_buttons([button]).spec.check(&[]);
            checked.unwrap_err().to_string()
        };
        let publish = || SaveButton::<Post>::new("publish");
        for (button, says) in [
            (publish(), "sets nothing"),
            (SaveButton::<Post>::new("").set(Post::PUBLISHED, true), "has no name"),
            (publish().set(Post::VIEWS, 1), "which the form has no field for"),
            (publish().set(Post::TITLE, "A"), "which no page of the form writes"),
            (publish().set(Post::SECRET, "hunter2"), "it sets no password"),
        ] {
            let problem = problem(button);
            assert!(problem.contains(says), "{problem}");
        }
        assert_eq!(
            save_buttons_problem(&form().spec, "the action `publish`'s modal").unwrap(),
            "the action `publish`'s modal can't have the save buttons `mark-read`, `publish`, `retire`: only the form \
             of a resource or of a relation manager saves a record with them, so remove them"
        );
    }
}
