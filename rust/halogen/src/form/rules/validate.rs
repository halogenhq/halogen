use std::collections::HashSet;

use laravel::validation::{self, InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use super::field_rules::{FieldRules, Others};
use super::{RuleKind, Wording};
use crate::form::expr::FieldStates;
use crate::form::translatable;
use crate::form::with_attribute;
use crate::form::{Field, FieldAccess, FormSpec, OUTER, Operation, texts};
use crate::schema::ContentLocale;

impl FormSpec {
    #[cfg(test)]
    pub(crate) fn rules<R: Into<Rule>>(
        &self,
        operation: Operation,
        mut unique: impl FnMut(&'static str) -> R,
    ) -> Rules {
        self.extend_rules(
            Rules::new(),
            operation,
            &Map::new(),
            &FieldStates::default(),
            |name| Some(unique(name)),
            &Wording::english(),
        )
    }

    // On edit it must ignore the record being edited, so that the record can keep its own value.
    pub(crate) fn extend_rules<R: Into<Rule>>(
        &self,
        rules: Rules,
        operation: Operation,
        input: &Map<String, Value>,
        states: &FieldStates,
        mut unique: impl FnMut(&'static str) -> Option<R>,
        wording: &Wording,
    ) -> Rules {
        let named = |is: fn(&FieldRules) -> bool| {
            self.fields()
                .filter(|field| is(field.field_rules()))
                .map(Field::name)
                .collect()
        };
        let others = Others {
            input,
            numbers: named(FieldRules::is_number),
            days: named(FieldRules::is_day),
        };
        self.fields()
            .filter(|field| !field.is_hidden_on(operation) && !states.is_excluded(field.name()))
            .fold(rules, |rules, field| {
                let name = field.name();
                let required =
                    field.is_required_on(operation) || states.is_required(name) || field.lacks(input.get(name));
                let field_rules = field.field_rules();
                if field.is_translatable() {
                    return locale_rules(rules, field, required, input.get(name), wording);
                }
                let rules = if field_rules.is_mistyped(input.get(name)) {
                    refused_as_text(rules, name, wording)
                } else {
                    rules
                };
                let rules = rules
                    .field(
                        name,
                        field_rules.rules(required, Some(wording), Some(&others), states.kept(name)),
                    )
                    .label(name, field_rules.attribute(&field.label()));
                let rules = if field_rules.each.is_empty() {
                    rules
                } else {
                    let stop = field_rules.has_mistyped_item(input.get(name)).then(Rule::bail);
                    rules.each_value(name, stop.into_iter().chain(field_rules.each_rules(wording)))
                };
                let rules = match field.is_unique().then(|| unique(name)).flatten() {
                    Some(unique) => {
                        let unique = unique.into();
                        let key = super::key_of(RuleKind::Unique);
                        rules.field(
                            name,
                            [field_rules.with_message(RuleKind::Unique, key, unique, Some(wording))],
                        )
                    }
                    None => rules,
                };
                if field.is_nullable() {
                    rules.nullable(name)
                } else {
                    rules
                }
            })
    }

    #[cfg(test)]
    pub(crate) async fn validate<R: Into<Rule>>(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        record: Option<&Map<String, Value>>,
        unique: impl FnMut(&'static str) -> R,
    ) -> laravel::Result<Map<String, Value>> {
        let access = FieldAccess::default();
        let (states, mut input) = self.resolve(operation, input, record, &access, &[], &Wording::english())?;
        self.validate_resolved(operation, &states, &mut input, &access, Rules::new(), unique)
            .await?;
        Ok(input)
    }

    pub(crate) async fn validate_resolved<R: Into<Rule>>(
        &self,
        operation: Operation,
        states: &FieldStates,
        input: &mut Map<String, Value>,
        access: &FieldAccess,
        rules: Rules,
        mut unique: impl FnMut(&'static str) -> R,
    ) -> laravel::Result<()> {
        let wording = Wording::current().await;
        let mut errors = match self
            .extend_rules(rules, operation, input, states, |name| Some(unique(name)), &wording)
            .validate(input)
            .await
        {
            Ok(()) => InvalidInput::new(),
            Err(validation::ValidationError::Invalid(errors)) => errors,
            Err(validation::ValidationError::Failed(error)) => return Err(error),
        };
        self.check_translations(input, &mut errors, &wording);
        self.check_disabled_options(input, access, &mut errors, &wording);
        self.resolve_items(operation, states, input, access, &mut errors)
            .await?;
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }
}

// The value's type is all that its error says: a rule of the text's length or format would refuse the value too, in
// words of its own.
fn refused_as_text(rules: Rules, path: &str, wording: &Wording) -> Rules {
    let message = wording.message("validation.string");
    rules
        .field(path, [Rule::bail(), Rule::string().message(message.clone())])
        .invalid(path, message)
}

// Each content locale's value takes the field's rules under `title.vi`, labelled with the locale, and those that the
// field requires take `required`.
fn locale_rules(rules: Rules, field: &Field, required: bool, value: Option<&Value>, wording: &Wording) -> Rules {
    let locales = translatable::current()
        .map(|locales| locales.available)
        .unwrap_or_default();
    locale_rules_in(rules, field, required, value, locales, wording)
}

pub(crate) fn locale_rules_in(
    rules: Rules,
    field: &Field,
    required: bool,
    value: Option<&Value>,
    locales: Vec<ContentLocale>,
    wording: &Wording,
) -> Rules {
    let field_rules = field.field_rules();
    let attribute = field_rules.attribute(&field.label());
    let first = locales.first().map(|locale| locale.code.clone());
    let required = if required {
        field.locales_required_after(first)
    } else {
        Vec::new()
    };
    locales.into_iter().fold(rules, |rules, locale| {
        let path = format!("{}.{}", field.name(), locale.code);
        let rules = if field_rules.is_mistyped(value.and_then(|value| value.get(&locale.code))) {
            refused_as_text(rules, &path, wording)
        } else {
            rules
        };
        rules
            .field(
                path.clone(),
                field_rules.rules(required.contains(&locale.code), Some(wording), None, &[]),
            )
            .label(path.clone(), format!("{attribute} ({})", locale.label))
            .nullable(path)
    })
}

impl FormSpec {
    // The options that `disabled_options_with` keeps the user from choosing, which the field's own rules allow, but
    // for those that the record holds.
    pub(crate) fn check_disabled_options(
        &self,
        input: &Map<String, Value>,
        access: &FieldAccess,
        errors: &mut InvalidInput,
        wording: &Wording,
    ) {
        for field in self.fields() {
            let (Some(disabled), Some(value)) = (access.disabled_options_of(field.name()), input.get(field.name()))
            else {
                continue;
            };
            let kept = access.kept_choices(field.name());
            if texts(value)
                .iter()
                .any(|value| disabled.contains(value) && !kept.contains(value))
            {
                let label = field.field_rules().attribute(&field.label());
                errors.add(field.name(), with_attribute(&wording.message("validation.in"), &label));
            }
        }
    }

    // A locked field submits nothing, whatever the input holds, but an import writes the columns that it names, which
    // the page may show disabled or read-only.
    pub(crate) fn resolve(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        record: Option<&Map<String, Value>>,
        access: &FieldAccess,
        imported: &[String],
        wording: &Wording,
    ) -> laravel::Result<(FieldStates, Map<String, Value>)> {
        self.resolve_with_open(operation, input, record, access, imported, &HashSet::new(), wording)
    }

    // `open` is what a save button left open (see `press`).
    #[expect(clippy::too_many_arguments, reason = "the write path passes each of them")]
    pub(crate) fn resolve_with_open(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        record: Option<&Map<String, Value>>,
        access: &FieldAccess,
        imported: &[String],
        open: &HashSet<&'static str>,
        wording: &Wording,
    ) -> laravel::Result<(FieldStates, Map<String, Value>)> {
        let (states, values) = self.states(operation, &input, record, access, imported, open, wording)?;
        let fields: Vec<&Field> = self.fields().filter(|field| !field.is_hidden_on(operation)).collect();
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

    // The states of the fields of `operation`'s page over `input`, and the values that the page then holds.
    #[expect(clippy::too_many_arguments, reason = "the write path passes each of them")]
    pub(crate) fn states(
        &self,
        operation: Operation,
        input: &Map<String, Value>,
        record: Option<&Map<String, Value>>,
        access: &FieldAccess,
        imported: &[String],
        open: &HashSet<&'static str>,
        wording: &Wording,
    ) -> laravel::Result<(FieldStates, Map<String, Value>)> {
        self.check_items_for_processing(input)?;
        self.check_lists_for_processing(input, wording)?;
        let fields: Vec<&Field> = self.fields().filter(|field| !field.is_hidden_on(operation)).collect();
        let values = start_values(&fields, operation, input, record, access);
        let locked = |field: &Field| {
            let is_imported = imported.iter().any(|name| name == field.name());
            (!field.is_writable_on(operation) && !is_imported) || access.is_unread(field.name())
        };
        let mut states = FieldStates::resolve_with_open(&fields, &values, locked, open).map_err(|unsettled| {
            let mut errors = InvalidInput::new();
            for name in unsettled {
                let label = fields
                    .iter()
                    .find(|field| field.name() == name)
                    .map(|field| field.field_rules().attribute(&field.label()))
                    .unwrap_or_default();
                errors.add(name, with_attribute(&wording.message("validation.unsettled"), &label));
            }
            laravel::Error::from(errors)
        })?;
        states.around = self.values_around(&fields, &values, &states);
        states.exclude(access.left_out());
        states.kept = access.kept.clone();
        Ok((states, values))
    }

    // What the items of the form's lists read of it, once its own fields have settled.
    fn values_around(
        &self,
        fields: &[&Field],
        values: &Map<String, Value>,
        states: &FieldStates,
    ) -> Map<String, Value> {
        let names = self.names_read_by_items();
        let read: Map<String, Value> = names
            .iter()
            .map(|name| {
                let value = values.get(*name).filter(|_| !states.is_excluded(name));
                ((*name).to_owned(), value.cloned().unwrap_or_default())
            })
            .collect();
        translatable::expression_values(fields.iter().copied(), &read)
            .unwrap_or(read)
            .into_iter()
            .map(|(name, value)| (format!("{OUTER}{name}"), value))
            .collect()
    }

    /// Whether a write of `input` requires the password of a user whom `access` asks for none, so that they confirm
    /// that it's them instead.
    pub(crate) fn requires_confirmation(
        &self,
        operation: Operation,
        input: &Map<String, Value>,
        record: Option<&Map<String, Value>>,
        access: &FieldAccess,
        open: &HashSet<&'static str>,
    ) -> bool {
        let confirmed = access.confirmed();
        if confirmed.is_empty() {
            return false;
        }
        let fields: Vec<&Field> = self.fields().filter(|field| !field.is_hidden_on(operation)).collect();
        let mut values = start_values(&fields, operation, input, record, access);
        values.retain(|name, _| !confirmed.contains(&name.as_str()));
        let locked = |field: &Field| {
            !field.is_writable_on(operation) || (access.is_unread(field.name()) && !confirmed.contains(&field.name()))
        };
        let Ok(states) = FieldStates::resolve_with_open(&fields, &values, locked, open) else {
            return true;
        };
        fields.iter().any(|field| {
            confirmed.contains(&field.name())
                && !states.is_excluded(field.name())
                && (field.is_required_on(operation) || states.is_required(field.name()))
        })
    }
}

// What the expressions read: the input, over what the operation's page starts with.
fn start_values(
    fields: &[&Field],
    operation: Operation,
    input: &Map<String, Value>,
    record: Option<&Map<String, Value>>,
    access: &FieldAccess,
) -> Map<String, Value> {
    let mut values = input.clone();
    for field in fields {
        let start = match operation {
            Operation::Create => access.default_of(field.name()).or(field.default_value()),
            Operation::Edit | Operation::View => record.and_then(|record| record.get(field.name())),
        };
        if let Some(start) = start {
            values.entry(field.name()).or_insert_with(|| start.clone());
        }
    }
    values
}
