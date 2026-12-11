//! How a form validates a request's input: the rules of the fields that its page shows over their
//! expressions' states, and the input it writes.

use laravel::validation::{self, InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use super::RuleKind;
use crate::form::expr::FieldStates;
use crate::form::{Field, FieldAccess, Form, Operation};

impl<M: 'static> Form<M> {
    /// `operation`'s rules without the fields' expressions.
    #[cfg(test)]
    pub(crate) fn rules<R: Into<Rule>>(&self, operation: Operation, unique: impl FnMut(&'static str) -> R) -> Rules {
        self.extend_rules(Rules::new(), operation, &FieldStates::default(), unique)
    }

    /// `rules`, followed by the rules of every field that `operation`'s page shows, labelled as the
    /// form labels the field, over the fields' `states`: a field that an expression hides or disables
    /// has none, and one that `required_when` requires is required. `unique` builds the `unique`
    /// rule of a column, such as `Rule::unique(Post::slug).ignore(post.id)` for `"slug"`, which the
    /// resource builds over its model's typed column. On edit it must ignore the record being
    /// edited, so that the record can keep its own value.
    pub(crate) fn extend_rules<R: Into<Rule>>(
        &self,
        rules: Rules,
        operation: Operation,
        states: &FieldStates,
        mut unique: impl FnMut(&'static str) -> R,
    ) -> Rules {
        self.fields()
            .filter(|field| !field.is_hidden_on(operation) && !states.is_excluded(field.name()))
            .fold(rules, |rules, field| {
                let name = field.name();
                let required = field.is_required_on(operation) || states.is_required(name);
                let field_rules = field.field_rules();
                let rules = rules
                    .field(name, field_rules.rules(required))
                    .label(name, field_rules.attribute(&field.label()));
                let rules = if field_rules.each.is_empty() {
                    rules
                } else {
                    rules.each_value(name, field_rules.each.clone())
                };
                let rules = if field.is_unique() {
                    rules.field(name, [field_rules.with_message(RuleKind::Unique, unique(name).into())])
                } else {
                    rules
                };
                if field.is_nullable() {
                    rules.nullable(name)
                } else {
                    rules
                }
            })
    }

    /// Validates `operation`'s input, with the fields' expressions and each repeater item's own rules,
    /// and returns what it writes.
    #[cfg(test)]
    pub(crate) async fn validate<R: Into<Rule>>(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        record: Option<&Map<String, Value>>,
        unique: impl FnMut(&'static str) -> R,
    ) -> laravel::Result<Map<String, Value>> {
        let access = FieldAccess::default();
        let (states, mut input) = self.resolve(operation, input, record, &access, &[])?;
        self.validate_resolved(operation, &states, &mut input, &access, Rules::new(), unique)
            .await?;
        Ok(input)
    }

    /// Validates `input`, which [`resolve`](Self::resolve) resolved to `states`, with `rules` and
    /// the fields' own, then resolves and validates the items of its repeaters and builders in
    /// place, each with its own form's rules, as a user with `access` to the form may write them.
    pub(crate) async fn validate_resolved<R: Into<Rule>>(
        &self,
        operation: Operation,
        states: &FieldStates,
        input: &mut Map<String, Value>,
        access: &FieldAccess,
        rules: Rules,
        unique: impl FnMut(&'static str) -> R,
    ) -> laravel::Result<()> {
        let mut errors = match self
            .extend_rules(rules, operation, states, unique)
            .validate(input)
            .await
        {
            Ok(()) => InvalidInput::new(),
            Err(validation::ValidationError::Invalid(errors)) => errors,
            Err(validation::ValidationError::Failed(error)) => return Err(error),
        };
        self.resolve_items(operation, input, access, &mut errors).await?;
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }

    /// The states of the fields that `operation`'s page shows, and the values it writes, over
    /// `input`. The expressions see the values the page starts with for the fields that the input
    /// leaves out: on create, their `default`, which the create also writes, and on edit, their
    /// value in `record`, which the edit doesn't write back. A field that the page shows disabled
    /// or read-only, or that the user's `access` locks, submits nothing, whatever the input holds.
    /// `imported` is empty, except for a row of an import, which names the columns it writes: an
    /// import writes them even when the page shows them disabled or read-only, as a column that only
    /// an import sets, and its update writes nothing else, so that the record keeps what the file
    /// lacks.
    /// Fails with a `422` on the fields whose expressions never settle, and before anything, with a
    /// `413` when a repeater's input holds more items than it processes, or a `422` when another list
    /// input holds more values than its field processes.
    pub(crate) fn resolve(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        record: Option<&Map<String, Value>>,
        access: &FieldAccess,
        imported: &[&str],
    ) -> laravel::Result<(FieldStates, Map<String, Value>)> {
        self.check_items_for_processing(&input)?;
        self.check_lists_for_processing(&input)?;
        let fields: Vec<&Field> = self.fields().filter(|field| !field.is_hidden_on(operation)).collect();
        let mut values = input.clone();
        for field in &fields {
            let start = match operation {
                Operation::Create => access.default_of(field.name()).or(field.default_value()),
                Operation::Edit | Operation::View => record.and_then(|record| record.get(field.name())),
            };
            if let Some(start) = start {
                values.entry(field.name()).or_insert_with(|| start.clone());
            }
        }
        let locked = |field: &Field| {
            let is_imported = imported.contains(&field.name());
            (!field.is_writable_on(operation) && !is_imported)
                || (operation == Operation::Edit && !imported.is_empty() && !is_imported)
                || access.is_locked(field.name())
        };
        let states = FieldStates::resolve(&fields, &values, locked).map_err(|unsettled| {
            let mut errors = InvalidInput::new();
            for name in unsettled {
                let label = fields
                    .iter()
                    .find(|field| field.name() == name)
                    .map(|field| field.field_rules().attribute(&field.label()))
                    .unwrap_or_default();
                errors.add(name, format!("The {label} field's expressions never settle."));
            }
            laravel::Error::from(errors)
        })?;
        let written = match operation {
            Operation::Create => values,
            Operation::Edit | Operation::View => input,
        };
        let values = written
            .into_iter()
            .filter_map(|(key, value)| {
                let field = fields
                    .iter()
                    .find(|field| field.name() == key && !states.is_excluded(&key) && field.is_dehydrated(&value))?;
                let value = field.dehydrate_state(value);
                Some((key, value))
            })
            .collect();
        Ok((states, values))
    }
}
