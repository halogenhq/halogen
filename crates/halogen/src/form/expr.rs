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
        let operands = |expr| match expr {
            Expr::And { exprs } => exprs,
            expr => vec![expr],
        };
        let mut exprs = operands(self.expr);
        exprs.extend(operands(other.expr));
        Self::from_expr(Expr::And { exprs })
    }

    /// At least one of the conditions holds.
    pub fn or(self, other: Self) -> Self {
        let operands = |expr| match expr {
            Expr::Or { exprs } => exprs,
            expr => vec![expr],
        };
        let mut exprs = operands(self.expr);
        exprs.extend(operands(other.expr));
        Self::from_expr(Expr::Or { exprs })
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

    pub fn expr(&self) -> &Expr {
        &self.expr
    }

    fn from_expr(expr: Expr) -> Self {
        Self {
            expr,
            model: PhantomData,
        }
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
/// submit nothing, because a condition hides or disables them, and those that `required_when`
/// requires.
#[derive(Debug, Clone, Default)]
pub(crate) struct FieldStates {
    excluded: HashSet<&'static str>,
    required: HashSet<&'static str>,
}

impl FieldStates {
    /// Evaluates the conditions of `fields`, those a page shows, over `input`. A field that a
    /// condition hides or disables submits nothing, which can change the other fields' conditions,
    /// so this repeats until no field's state changes, as the browser does before it submits.
    /// Conditions that never settle stop after one round per field, as they do in the browser.
    pub(crate) fn resolve(fields: &[&Field], input: &Map<String, Value>) -> Self {
        let mut states = Self::default();
        if !fields.iter().any(|field| field.has_conditions()) {
            return states;
        }
        let values_without = |excluded: &HashSet<&str>| -> Map<String, Value> {
            fields
                .iter()
                .filter(|field| !excluded.contains(field.name()))
                .filter_map(|field| Some((field.name().to_owned(), input.get(field.name())?.clone())))
                .collect()
        };
        let mut values = values_without(&states.excluded);
        for _ in 0..=fields.len() {
            let mut excluded = HashSet::new();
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
                break;
            }
            states.excluded = excluded;
            values = values_without(&states.excluded);
        }
        states
    }

    /// Whether a condition hides or disables the field, which then submits nothing: it is neither
    /// validated nor written.
    pub(crate) fn is_excluded(&self, name: &str) -> bool {
        self.excluded.contains(name)
    }

    /// Whether the field's `required_when` holds.
    pub(crate) fn is_required(&self, name: &str) -> bool {
        self.required.contains(name)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{DateTimePicker, Form, FormComponent, Operation, Select, TextInput, Toggle};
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
        form.resolve(Operation::Create, &values(input))
    }

    #[test]
    fn hidden_and_disabled_fields_submit_nothing_for_the_other_conditions() {
        let form = Form::<Post>::new().schema((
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
    fn conditions_that_never_settle_stop() {
        let form = Form::<Post>::new().schema((TextInput::new(Post::TITLE).hidden_when(field(Post::TITLE).filled()),));
        // Hidden while filled, then shown once it submits nothing: after one round per field, the
        // browser keeps the state of the last round, and so does the server.
        let states = resolve(&form, json!({ "title": "a" }));
        assert!(!states.is_excluded("title"));
        let plain = Form::<Post>::new().schema((Select::new(Post::ID),));
        assert!(!resolve(&plain, json!({ "id": null })).is_excluded("id"));
    }
}
