//! Conditions on a form's live values, for the `visible_when`, `hidden_when`, `required_when` and
//! `disabled_when` modifiers of its fields. The browser evaluates them as the user edits the form,
//! and the server evaluates them again on the submitted values.

use std::collections::HashSet;
use std::fmt;
use std::marker::PhantomData;
use std::ops::Not;

use serde_json::{Map, Value};

use super::Field;
use crate::model_column::{Boolean, ModelColumn};
use crate::schema::Expr;

/// The live value of the form's field for `column`, to build a [`Condition`] on, as in
/// `DateTimePicker::new(Post::published_at).visible_when(field(Post::published).is_true())`.
///
/// The value is the one the form submits: a select's options are strings, which equal the numbers
/// they write, and a field that submits nothing, because it is hidden or disabled, reads as `null`.
pub fn field<M, C: ModelColumn<M>>(column: C) -> FieldRef<M, C::Value> {
    FieldRef {
        name: column.name(),
        types: PhantomData,
    }
}

/// A form field of the model `M` whose column holds a `T`, from [`field`].
pub struct FieldRef<M, T> {
    name: &'static str,
    types: PhantomData<fn() -> (M, T)>,
}

impl<M, T> FieldRef<M, T> {
    /// The value equals `value`, as in `field(Post::status).eq("draft")`.
    pub fn eq(self, value: impl Into<Value>) -> Condition<M> {
        Condition::from_expr(Expr::Eq {
            field: self.name.into(),
            value: value.into(),
        })
    }

    /// The value equals one of `values`. A multiple select's list holds when one of its items does.
    pub fn is_in<V: Into<Value>>(self, values: impl IntoIterator<Item = V>) -> Condition<M> {
        Condition::from_expr(Expr::IsIn {
            field: self.name.into(),
            values: values.into_iter().map(Into::into).collect(),
        })
    }

    /// The value isn't `null`, blank text, an empty list or an empty object. `false` and `0` are filled.
    pub fn filled(self) -> Condition<M> {
        Condition::from_expr(Expr::Filled {
            field: self.name.into(),
        })
    }
}

impl<M, T: Boolean> FieldRef<M, T> {
    /// The switch is on.
    pub fn is_true(self) -> Condition<M> {
        Condition::from_expr(Expr::IsTrue {
            field: self.name.into(),
        })
    }
}

/// A condition on the live values of a `Form<M>`, built from [`field`]. It combines with
/// [`and`](Self::and), [`or`](Self::or) and [`not`](Self::not), or `!`.
pub struct Condition<M> {
    expr: Expr,
    model: PhantomData<fn() -> M>,
}

impl<M> Condition<M> {
    /// Both conditions hold.
    pub fn and(self, other: Self) -> Self {
        Self::from_expr(all_of([self.expr, other.expr]))
    }

    /// At least one of the conditions holds.
    pub fn or(self, other: Self) -> Self {
        Self::from_expr(any_of([self.expr, other.expr]))
    }

    /// The condition doesn't hold.
    #[expect(
        clippy::should_implement_trait,
        reason = "it also implements `Not`, which needs an import to call"
    )]
    pub fn not(self) -> Self {
        Self::from_expr(match self.expr {
            Expr::Not { expr } => *expr,
            expr => Expr::Not { expr: Box::new(expr) },
        })
    }

    fn from_expr(expr: Expr) -> Self {
        Self {
            expr,
            model: PhantomData,
        }
    }
}

/// Every one of `exprs` holds: the one expression, or an `And` of their operands.
pub(crate) fn all_of(exprs: impl IntoIterator<Item = Expr>) -> Expr {
    let mut operands: Vec<Expr> = exprs
        .into_iter()
        .flat_map(|expr| match expr {
            Expr::And { exprs } => exprs,
            expr => vec![expr],
        })
        .collect();
    match operands.len() {
        1 => operands.remove(0),
        _ => Expr::And { exprs: operands },
    }
}

/// At least one of `exprs` holds: the one expression, or an `Or` of their operands.
pub(crate) fn any_of(exprs: impl IntoIterator<Item = Expr>) -> Expr {
    let mut operands: Vec<Expr> = exprs
        .into_iter()
        .flat_map(|expr| match expr {
            Expr::Or { exprs } => exprs,
            expr => vec![expr],
        })
        .collect();
    match operands.len() {
        1 => operands.remove(0),
        _ => Expr::Or { exprs: operands },
    }
}

impl<M> Not for Condition<M> {
    type Output = Self;

    fn not(self) -> Self {
        Condition::not(self)
    }
}

impl<M> Clone for Condition<M> {
    fn clone(&self) -> Self {
        Self::from_expr(self.expr.clone())
    }
}

impl<M> fmt::Debug for Condition<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Condition").field(&self.expr).finish()
    }
}

impl<M> From<Condition<M>> for Expr {
    fn from(condition: Condition<M>) -> Self {
        condition.expr
    }
}

/// What a field's conditions make of it over the form's values.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct FieldState {
    /// `visible_when` fails or `hidden_when` holds.
    pub(crate) hidden: bool,
    /// `required_when` holds.
    pub(crate) required: bool,
    /// `disabled_when` holds.
    pub(crate) disabled: bool,
}

/// What the conditions of a form's fields make of them over one submitted input: the fields that
/// submit nothing, because they are locked or a condition hides or disables them, and those that
/// `required_when` requires.
#[derive(Debug, Clone, Default)]
pub(crate) struct FieldStates {
    excluded: HashSet<&'static str>,
    required: HashSet<&'static str>,
}

impl FieldStates {
    /// Evaluates the conditions of `fields`, those a page shows, over `values`. A field that is
    /// `locked`, such as a disabled or read-only one, submits nothing, and so does one that a
    /// condition hides or disables, which can change the other fields' conditions, so this repeats
    /// until no field's state changes, as the browser does before it submits.
    ///
    /// Conditions that read one another in a cycle may never settle (see [`condition_cycle`]): when
    /// a round per field, and one more, leave some field's state still changing, this fails with
    /// the fields whose state the last round changed, in form order, rather than pick one of the
    /// states they alternate between.
    pub(crate) fn resolve(
        fields: &[&Field],
        values: &Map<String, Value>,
        locked: impl Fn(&Field) -> bool,
    ) -> Result<Self, Vec<&'static str>> {
        let locked: HashSet<&'static str> = fields
            .iter()
            .filter(|field| locked(field))
            .map(|field| field.name())
            .collect();
        let mut states = Self {
            excluded: locked.clone(),
            required: HashSet::new(),
        };
        if !fields.iter().any(|field| field.has_conditions()) {
            return Ok(states);
        }
        let values_without = |excluded: &HashSet<&str>| -> Map<String, Value> {
            fields
                .iter()
                .filter(|field| !excluded.contains(field.name()))
                .filter_map(|field| Some((field.name().to_owned(), values.get(field.name())?.clone())))
                .collect()
        };
        let mut changed = Vec::new();
        for _ in 0..=fields.len() {
            let values = values_without(&states.excluded);
            let mut excluded = locked.clone();
            states.required.clear();
            for field in fields {
                let state = field.state(&values);
                if state.hidden || state.disabled {
                    excluded.insert(field.name());
                }
                if state.required {
                    states.required.insert(field.name());
                }
            }
            if excluded == states.excluded {
                return Ok(states);
            }
            changed = excluded.symmetric_difference(&states.excluded).copied().collect();
            states.excluded = excluded;
        }
        let mut unsettled = Vec::new();
        for field in fields {
            if changed.contains(&field.name()) && !unsettled.contains(&field.name()) {
                unsettled.push(field.name());
            }
        }
        Err(unsettled)
    }

    /// Whether the field is locked, or a condition hides or disables it, so that it submits nothing:
    /// it is neither validated nor written.
    pub(crate) fn is_excluded(&self, name: &str) -> bool {
        self.excluded.contains(name)
    }

    /// Whether the field's `required_when` holds.
    pub(crate) fn is_required(&self, name: &str) -> bool {
        self.required.contains(name)
    }
}

/// A cycle among the conditions that hide or disable `fields`: each field's `visible_when`,
/// `hidden_when` or `disabled_when` reads the next one's value, and the last one's reads the
/// first's. Such conditions may never settle, since hiding or disabling a field changes the value
/// that decides it. `required_when` can't take part: requiring a field doesn't change its value.
pub(crate) fn condition_cycle(fields: &[&Field]) -> Option<Vec<&'static str>> {
    let mut reads: Vec<(&'static str, Vec<&'static str>)> = Vec::new();
    for field in fields {
        let read = field
            .excluded_by()
            .into_iter()
            .filter_map(|name| fields.iter().map(|field| field.name()).find(|field| *field == name));
        match reads.iter_mut().find(|(name, _)| *name == field.name()) {
            Some((_, names)) => names.extend(read),
            None => reads.push((field.name(), read.collect())),
        }
    }
    let mut done = HashSet::new();
    let mut path = Vec::new();
    reads
        .iter()
        .find_map(|(name, _)| cycle_from(name, &reads, &mut done, &mut path))
}

/// The first cycle that the fields `name` reads, directly or not, lead back into, after `path`.
fn cycle_from(
    name: &'static str,
    reads: &[(&'static str, Vec<&'static str>)],
    done: &mut HashSet<&'static str>,
    path: &mut Vec<&'static str>,
) -> Option<Vec<&'static str>> {
    if let Some(start) = path.iter().position(|field| *field == name) {
        return Some(path[start..].to_vec());
    }
    if done.contains(name) {
        return None;
    }
    path.push(name);
    let (_, read) = reads.iter().find(|(field, _)| *field == name)?;
    if let Some(cycle) = read.iter().find_map(|next| cycle_from(next, reads, done, path)) {
        return Some(cycle);
    }
    path.pop();
    done.insert(name);
    None
}

/// Adds the names of the fields that `expr` reads to `names`.
pub(crate) fn fields_read<'a>(expr: &'a Expr, names: &mut Vec<&'a str>) {
    match expr {
        Expr::IsTrue { field } | Expr::Eq { field, .. } | Expr::IsIn { field, .. } | Expr::Filled { field } => {
            names.push(field);
        }
        Expr::And { exprs } | Expr::Or { exprs } => exprs.iter().for_each(|expr| fields_read(expr, names)),
        Expr::Not { expr } => fields_read(expr, names),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use laravel::validation::InvalidInput;

    use super::*;
    use crate::form::{DateTimePicker, FieldAccess, Form, FormComponent, Operation, Select, TextInput, Toggle};
    use crate::model_column::fixtures::Post;

    fn json<M>(condition: Condition<M>) -> Value {
        serde_json::to_value(Expr::from(condition)).unwrap()
    }

    fn values(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    #[test]
    fn fields_build_expressions() {
        assert_eq!(
            json(field(Post::PUBLISHED).is_true()),
            json!({ "op": "isTrue", "field": "published" })
        );
        assert_eq!(
            json(field(Post::TITLE).eq("Hello")),
            json!({ "op": "eq", "field": "title", "value": "Hello" })
        );
        assert_eq!(
            json(field(Post::ID).is_in([1, 2])),
            json!({ "op": "isIn", "field": "id", "values": [1, 2] })
        );
        assert_eq!(
            json(field(Post::BODY).filled()),
            json!({ "op": "filled", "field": "body" })
        );
        assert_eq!(
            json(field(Post::BODY).eq(None::<String>)),
            json!({ "op": "eq", "field": "body", "value": null })
        );
    }

    #[test]
    fn conditions_combine_into_flat_lists() {
        let published = || field(Post::PUBLISHED).is_true();
        let titled = || field(Post::TITLE).filled();
        assert_eq!(
            json(published().and(titled()).and(field(Post::BODY).filled())),
            json!({ "op": "and", "exprs": [
                { "op": "isTrue", "field": "published" },
                { "op": "filled", "field": "title" },
                { "op": "filled", "field": "body" },
            ] })
        );
        assert_eq!(
            json(published().or(titled().and(published())).or(titled())),
            json!({ "op": "or", "exprs": [
                { "op": "isTrue", "field": "published" },
                { "op": "and", "exprs": [{ "op": "filled", "field": "title" }, { "op": "isTrue", "field": "published" }] },
                { "op": "filled", "field": "title" },
            ] })
        );
        assert_eq!(
            json(published().not()),
            json!({ "op": "not", "expr": { "op": "isTrue", "field": "published" } })
        );
        assert_eq!(json(!!published()), json(published()));
        assert_eq!(
            format!("{:?}", published().clone()),
            "Condition(IsTrue { field: \"published\" })"
        );
    }

    #[test]
    fn modifiers_put_conditions_in_the_schema() {
        let input = TextInput::new(Post::SECRET)
            .visible_when(field(Post::PUBLISHED).is_true())
            .hidden_when(field(Post::TITLE).eq("Secret"))
            .required_when(field(Post::BODY).filled())
            .disabled_when(!field(Post::TITLE).filled());
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&input)).unwrap();
        assert_eq!(schema["visibleWhen"], json!({ "op": "isTrue", "field": "published" }));
        assert_eq!(
            schema["hiddenWhen"],
            json!({ "op": "eq", "field": "title", "value": "Secret" })
        );
        assert_eq!(schema["requiredWhen"], json!({ "op": "filled", "field": "body" }));
        assert_eq!(
            schema["disabledWhen"],
            json!({ "op": "not", "expr": { "op": "filled", "field": "title" } })
        );
        let plain = serde_json::to_value(FormComponent::<Post>::to_schema(&Toggle::new(Post::PUBLISHED))).unwrap();
        assert!(plain.get("visibleWhen").is_none());
    }

    fn resolve(form: &Form<Post>, input: Value) -> FieldStates {
        form.resolve(Operation::Create, values(input), None, &FieldAccess::default(), &[])
            .unwrap()
            .0
    }

    #[test]
    fn hidden_and_disabled_fields_submit_nothing_for_the_other_conditions() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            DateTimePicker::new(Post::PUBLISHED_AT).visible_when(field(Post::PUBLISHED).is_true()),
            TextInput::new(Post::TITLE).required_when(field(Post::PUBLISHED_AT).filled()),
            TextInput::new(Post::BODY).disabled_when(field(Post::TITLE).eq("locked")),
            TextInput::new(Post::SECRET).hidden_when(field(Post::BODY).filled()),
        ));
        let at = "2026-12-02T10:00:00Z";
        let shown = resolve(
            &form,
            json!({ "published": true, "published_at": at, "title": "a", "body": "b" }),
        );
        assert!(!shown.is_excluded("published_at") && shown.is_required("title"));
        assert!(shown.is_excluded("secret"));

        let hidden = resolve(
            &form,
            json!({ "published": false, "published_at": at, "title": "locked", "body": "b" }),
        );
        assert!(hidden.is_excluded("published_at"));
        assert!(!hidden.is_required("title"), "a hidden field reads as null");
        assert!(hidden.is_excluded("body"));
        assert!(!hidden.is_excluded("secret"), "a disabled field reads as null");
        assert!(!hidden.is_excluded("published") && !hidden.is_excluded("title"));
    }

    #[test]
    fn conditions_that_never_settle_fail() {
        let form =
            Form::<Post>::new().components((TextInput::new(Post::TITLE).hidden_when(field(Post::TITLE).filled()),));
        // Hidden while filled, then shown once it submits nothing: rather than keep whichever
        // state the last round left, the server rejects the input, as the browser leaves the field out.
        let unsettled = |form: &Form<Post>, input| {
            let error = form
                .resolve(Operation::Create, values(input), None, &FieldAccess::default(), &[])
                .unwrap_err();
            assert_eq!(error.status(), laravel::http::StatusCode::UNPROCESSABLE_ENTITY);
            let invalid = error.downcast_ref::<InvalidInput>().expect("an error bag");
            invalid.errors().clone().into_iter().collect::<Vec<_>>()
        };
        assert_eq!(
            unsettled(&form, json!({ "title": "a" })),
            [(
                "title".to_owned(),
                vec!["The title field's conditions never settle.".to_owned()]
            )]
        );
        assert!(
            !resolve(&form, json!({})).is_excluded("title"),
            "an empty title settles as shown"
        );

        let mutual = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).hidden_when(field(Post::BODY).filled()),
            TextInput::new(Post::BODY).visible_when(field(Post::TITLE).filled()),
            TextInput::new(Post::SECRET).disabled_when(field(Post::TITLE).filled()),
        ));
        let fields = unsettled(&mutual, json!({ "title": "a", "body": "b", "secret": "c" }));
        assert_eq!(
            fields.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(),
            ["body", "secret"],
            "the fields whose state the last round changed"
        );

        let plain = Form::<Post>::new().components((Select::new(Post::ID),));
        assert!(!resolve(&plain, json!({ "id": null })).is_excluded("id"));
    }

    #[test]
    fn a_cycle_among_conditions_is_found() {
        let cycle = |form: Form<Post>| condition_cycle(&form.fields().collect::<Vec<_>>());
        assert_eq!(
            cycle(Form::new().components((TextInput::new(Post::TITLE).disabled_when(field(Post::TITLE).filled()),))),
            Some(vec!["title"])
        );
        assert_eq!(
            cycle(
                Form::new().components((
                    Toggle::new(Post::PUBLISHED),
                    TextInput::new(Post::TITLE)
                        .hidden_when(field(Post::PUBLISHED).is_true().and(field(Post::SECRET).filled())),
                    TextInput::new(Post::BODY).visible_when(field(Post::TITLE).filled()),
                    TextInput::new(Post::SECRET).disabled_when(!field(Post::BODY).eq("x")),
                ))
            ),
            Some(vec!["title", "secret", "body"])
        );
        assert_eq!(
            cycle(
                Form::new().components((
                    Toggle::new(Post::PUBLISHED).disabled_when(field(Post::TITLE).eq("locked")),
                    DateTimePicker::new(Post::PUBLISHED_AT).visible_when(field(Post::PUBLISHED).is_true()),
                    TextInput::new(Post::TITLE)
                        .required_when(field(Post::TITLE).filled().or(field(Post::PUBLISHED_AT).filled()))
                        .visible_when(field(Post::FEATURED).filled()),
                ))
            ),
            None,
            "required_when doesn't change a value, and a name that isn't a field reads as null"
        );
    }

    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct FieldCase {
        name: String,
        visible_when: Option<Expr>,
        hidden_when: Option<Expr>,
        required_when: Option<Expr>,
        disabled_when: Option<Expr>,
    }

    #[derive(serde::Deserialize)]
    struct StateCase {
        name: String,
        fields: Vec<FieldCase>,
        values: Map<String, Value>,
        excluded: Option<Vec<String>>,
        required: Option<Vec<String>>,
        unsettled: Option<Vec<String>>,
    }

    /// The cases that the Rust and the TypeScript resolvers share.
    #[test]
    fn resolves_every_shared_case() {
        #[derive(serde::Deserialize)]
        struct Fixture {
            cases: Vec<StateCase>,
        }
        let fixture: Fixture =
            serde_json::from_str(include_str!("../../../halogen-schema/fixtures/field-state-cases.json")).unwrap();
        for case in fixture.cases {
            let fields: Vec<Field> = case
                .fields
                .into_iter()
                .map(|spec| {
                    let mut field = Field::new(spec.name.leak(), true);
                    if let Some(expr) = spec.visible_when {
                        field.set_visible_when(expr);
                    }
                    if let Some(expr) = spec.hidden_when {
                        field.set_hidden_when(expr);
                    }
                    if let Some(expr) = spec.required_when {
                        field.set_required_when(expr);
                    }
                    if let Some(expr) = spec.disabled_when {
                        field.set_disabled_when(expr);
                    }
                    field
                })
                .collect();
            let fields: Vec<&Field> = fields.iter().collect();
            let names = |filter: &dyn Fn(&str) -> bool| -> Vec<String> {
                fields
                    .iter()
                    .map(|field| field.name())
                    .filter(|name| filter(name))
                    .map(str::to_owned)
                    .collect()
            };
            match FieldStates::resolve(&fields, &case.values, |_| false) {
                Ok(states) => {
                    assert_eq!(case.unsettled, None, "{}", case.name);
                    assert_eq!(
                        Some(names(&|name| states.is_excluded(name))),
                        case.excluded,
                        "{}",
                        case.name
                    );
                    assert_eq!(
                        Some(names(&|name| states.is_required(name))),
                        case.required,
                        "{}",
                        case.name
                    );
                }
                Err(unsettled) => {
                    let unsettled: Vec<String> = unsettled.into_iter().map(str::to_owned).collect();
                    assert_eq!(Some(unsettled), case.unsettled, "{}", case.name);
                }
            }
        }
    }
}
