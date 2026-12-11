//! The rules of a resource's `fn rules`, typed by the columns they check.

use std::marker::PhantomData;

use laravel::validation;
use serde::Serialize;

use crate::model_column::ModelColumn;

/// The rules that a resource's `fn rules` adds to those of its form's fields, each on a column of
/// the form's model, as in
///
/// ```ignore
/// fn rules(user: &User, _record: Option<&Post>) -> Rules<Post> {
///     Rules::new().field(Post::user_id, [Rule::one_of([user.id])])
/// }
/// ```
///
/// The column is typed, so a misspelt one doesn't compile, and so is each [`Rule`]: its values are
/// of the column's type. The panel fails to boot on a rule for a column that the form has no field
/// for, since its input is never written.
#[must_use]
pub struct Rules<M> {
    columns: Vec<(&'static str, Vec<validation::Rule>)>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for Rules<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Rules").finish_non_exhaustive()
    }
}

impl<M> Rules<M> {
    /// No rules.
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            model: PhantomData,
        }
    }

    /// Adds `rules` on `column`'s field, after those the form gives it.
    pub fn field<C: ModelColumn<M>>(mut self, column: C, rules: impl IntoIterator<Item = Rule<C::Value>>) -> Self {
        self.columns
            .push((column.name(), rules.into_iter().map(|rule| rule.rule).collect()));
        self
    }
}

impl<M> Default for Rules<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> From<Rules<M>> for validation::Rules {
    fn from(rules: Rules<M>) -> Self {
        rules
            .columns
            .into_iter()
            .fold(Self::new(), |all, (column, rules)| all.field(column, rules))
    }
}

/// A rule on a column whose values are `V`, which [`Rules::field`] takes. `one_of` and `not_one_of`
/// take values of the column's type, as in `Rule::one_of([user.id])` for an `i64` column, and any
/// `laravel::validation::Rule` converts into one, as in
/// `Rule::from(laravel::validation::Rule::max_length(40))`.
pub struct Rule<V> {
    rule: validation::Rule,
    value: PhantomData<fn() -> V>,
}

impl<V> std::fmt::Debug for Rule<V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Rule").finish_non_exhaustive()
    }
}

impl<V> Rule<V> {
    /// Requires one of `values`, as they serialize: an `Option` column's `None` is never one.
    pub fn one_of(values: impl IntoIterator<Item = impl Into<V>>) -> Self
    where
        V: Serialize,
    {
        validation::Rule::one_of(texts(values)).into()
    }

    /// Rejects `values`, as they serialize.
    pub fn not_one_of(values: impl IntoIterator<Item = impl Into<V>>) -> Self
    where
        V: Serialize,
    {
        validation::Rule::not_one_of(texts(values)).into()
    }
}

impl<V> From<validation::Rule> for Rule<V> {
    fn from(rule: validation::Rule) -> Self {
        Self {
            rule,
            value: PhantomData,
        }
    }
}

/// The text of each value, as the input's scalar is compared with: text as it is, and numbers and
/// booleans as they print.
fn texts<V: Serialize>(values: impl IntoIterator<Item = impl Into<V>>) -> Vec<String> {
    values
        .into_iter()
        .filter_map(|value| crate::table::option_text(&serde_json::to_value(value.into()).ok()?))
        .collect()
}
