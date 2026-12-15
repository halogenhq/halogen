//! [`FieldRules`]: what validates one field, its rules with their kinds, messages and client hints,
//! and the rules of its own that `laravel::validation` doesn't have.

use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};
use schemars::Schema;
use serde_json::{Map, Value};

use super::{RuleKind, attribute};
use crate::form::Operation;
use crate::form::json_schema::{ULID, anchored, array_of, one_of, type_of, typed};
use crate::i18n::Label;
use crate::schema::InputMode;

/// What validates one field: whether it is required and unique, its rules in the order they were
/// declared with their kinds, the messages and the name that replace the rules' own, and the client
/// hints for the rules, which the field's schema and its JSON Schema carry. `Rules` can't be read
/// back or serialized (laravel/rust-framework#369), so the hints are kept beside the rules they
/// mirror.
#[derive(Debug, Clone, Default)]
pub(crate) struct FieldRules {
    required_on: Vec<Operation>,
    unique: bool,
    /// Whether each item of the list that holds the field must hold a value of its own.
    distinct: bool,
    rules: Vec<(Option<RuleKind>, Rule)>,
    messages: Vec<(RuleKind, Label)>,
    attribute: Option<Label>,
    max_length: Option<usize>,
    min_length: Option<usize>,
    patterns: Vec<String>,
    input_mode: Option<InputMode>,
    /// Where `rules` holds the options' rule, which new options replace.
    options: Option<usize>,
    /// The options that the field allows, by the text the browser sends, with their labels, and
    /// whether the field holds a list of them.
    choices: Option<(Vec<(String, String)>, bool)>,
    /// The keywords of the field's JSON Schema that its rules give and its browser hints don't, such
    /// as `format` or `minimum`.
    keywords: Map<String, Value>,
    /// The patterns of the field's JSON Schema that its browser hints don't carry, such as a phone
    /// number's.
    json_patterns: Vec<String>,
    /// The rules of each item of a list, such as a tags input's `tag_rules`.
    pub(super) each: Vec<Rule>,
    /// The `regex` patterns that don't compile, with why, which [`Form::check`] reports.
    invalid_patterns: Vec<(String, String)>,
}

/// The patterns that the browser checks a value against for the text rules that have one. Each
/// matches the whole value, as the `regex` rule's check does.
const ALPHA: &str = r"[\p{L}\p{M}]+";
const ALPHA_NUM: &str = r"[\p{L}\p{M}\p{N}]+";
const ALPHA_DASH: &str = r"[\p{L}\p{M}\p{N}_\-]+";
pub(super) const UUID: &str = r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}";
const HEX_COLOR: &str = r"#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})";

impl FieldRules {
    pub(crate) fn require_on(&mut self, operation: Operation) {
        if !self.required_on.contains(&operation) {
            self.required_on.push(operation);
        }
    }

    pub(crate) fn is_required_on(&self, operation: Operation) -> bool {
        self.required_on.contains(&operation)
    }

    pub(crate) fn max_length_hint(&self) -> Option<usize> {
        self.max_length
    }

    pub(crate) fn min_length_hint(&self) -> Option<usize> {
        self.min_length
    }

    /// The pattern of the field's text rules: theirs when it has one, or else one that matches a
    /// value that matches all of theirs.
    pub(crate) fn pattern_hint(&self) -> Option<String> {
        match &self.patterns[..] {
            [] => None,
            [pattern] => Some(pattern.clone()),
            patterns => Some(
                patterns
                    .iter()
                    .map(|pattern| format!("(?=(?:{pattern})$)"))
                    .chain([".*".to_owned()])
                    .collect(),
            ),
        }
    }

    pub(crate) fn input_mode_hint(&self) -> Option<InputMode> {
        self.input_mode
    }

    pub(crate) fn is_unique(&self) -> bool {
        self.unique
    }

    pub(crate) fn unique(&mut self) {
        self.unique = true;
    }

    pub(crate) fn is_distinct(&self) -> bool {
        self.distinct
    }

    pub(crate) fn distinct(&mut self) {
        self.distinct = true;
    }

    /// Adds a rule of the kind `kind`, with the format or the pattern that its kind gives the field's
    /// JSON Schema.
    pub(crate) fn add(&mut self, kind: RuleKind, rule: Rule) {
        let format = match kind {
            RuleKind::Email => Some("email"),
            RuleKind::Url => Some("uri"),
            RuleKind::Uuid => Some("uuid"),
            RuleKind::Ipv4 => Some("ipv4"),
            RuleKind::Ipv6 => Some("ipv6"),
            _ => None,
        };
        if let Some(format) = format {
            self.keywords.insert("format".into(), format.into());
        }
        if kind == RuleKind::Ulid {
            self.json_patterns.push(ULID.to_owned());
        }
        self.rules.push((Some(kind), rule));
    }

    /// Adds a rule of the kind `kind` that gives the field's JSON Schema `keyword`, such as a
    /// `max_value`'s `maximum`, in place of an earlier one.
    pub(crate) fn add_with_keyword(&mut self, kind: RuleKind, rule: Rule, keyword: &str, value: Value) {
        self.json_keyword(keyword, value);
        self.add(kind, rule);
    }

    /// Gives the field's JSON Schema `keyword`, in place of an earlier one, for a rule that its
    /// field checks on its own, such as a slider's bounds.
    pub(crate) fn json_keyword(&mut self, keyword: &str, value: Value) {
        self.keywords.insert(keyword.to_owned(), value);
    }

    /// Adds a rule of the kind `kind` whose value its JSON Schema matches whole against `pattern`,
    /// which the browser doesn't check, as a phone number's.
    pub(crate) fn add_with_json_pattern(&mut self, kind: RuleKind, rule: Rule, pattern: &str) {
        self.json_patterns.push(pattern.to_owned());
        self.add(kind, rule);
    }

    /// Adds a rule of the field's `rule(..)`, which has no kind.
    pub(crate) fn add_custom(&mut self, rule: Rule) {
        self.rules.push((None, rule));
    }

    /// Adds rules that each item of the field's list must pass, whose errors name the item, as
    /// `tags.1`.
    pub(crate) fn add_each(&mut self, rules: impl IntoIterator<Item = Rule>) {
        self.each.extend(rules);
    }

    /// Adds a rule of the kind `kind` that the browser checks with `pattern` too.
    fn add_with_pattern(&mut self, kind: RuleKind, rule: Rule, pattern: &str) {
        self.patterns.push(pattern.to_owned());
        self.add(kind, rule);
    }

    pub(crate) fn set_message(&mut self, kind: RuleKind, message: Label) {
        self.messages.retain(|(known, _)| *known != kind);
        self.messages.push((kind, message));
    }

    pub(crate) fn set_attribute(&mut self, attribute: Label) {
        self.attribute = Some(attribute);
    }

    /// The name that messages give the field labelled `label`: its `validation_attribute`, or else
    /// the label as [`attribute`] words it.
    pub(crate) fn attribute(&self, label: &str) -> String {
        self.attribute.as_ref().map_or_else(|| attribute(label), Label::text)
    }

    /// `rule`, of the kind `kind`, with the message that `validation_message` gave the kind.
    pub(crate) fn with_message(&self, kind: RuleKind, rule: Rule) -> Rule {
        match self.messages.iter().find(|(known, _)| *known == kind) {
            Some((_, message)) => rule.message(message.text()),
            None => rule,
        }
    }

    pub(crate) fn required(&self) -> Rule {
        self.with_message(RuleKind::Required, Rule::required())
    }

    pub(crate) fn max_length(&mut self, max: usize) {
        self.max_length = Some(max);
        self.add(RuleKind::MaxLength, Rule::max_length(max));
    }

    pub(crate) fn min_length(&mut self, min: usize) {
        self.min_length = Some(min);
        self.add(RuleKind::MinLength, Rule::min_length(min));
    }

    pub(crate) fn regex(&mut self, pattern: &str) {
        match Rule::regex(pattern) {
            Ok(rule) => self.add_with_pattern(RuleKind::Regex, rule, pattern),
            Err(error) => self.invalid_patterns.push((pattern.to_owned(), error.to_string())),
        }
    }

    pub(crate) fn not_regex(&mut self, pattern: &str) {
        match Rule::not_regex(pattern) {
            Ok(rule) => self.add(RuleKind::NotRegex, rule),
            Err(error) => self.invalid_patterns.push((pattern.to_owned(), error.to_string())),
        }
    }

    /// The first `regex` or `not_regex` pattern that doesn't compile, with why.
    pub(crate) fn invalid_pattern(&self) -> Option<&(String, String)> {
        self.invalid_patterns.first()
    }

    pub(crate) fn alpha(&mut self) {
        self.add_with_pattern(RuleKind::Alpha, Rule::alpha(), ALPHA);
    }

    pub(crate) fn alpha_num(&mut self) {
        self.add_with_pattern(RuleKind::AlphaNum, Rule::alpha_num(), ALPHA_NUM);
    }

    pub(crate) fn alpha_dash(&mut self) {
        self.add_with_pattern(RuleKind::AlphaDash, Rule::alpha_dash(), ALPHA_DASH);
    }

    pub(crate) fn uuid(&mut self) {
        self.add_with_pattern(RuleKind::Uuid, Rule::uuid(None), UUID);
    }

    pub(crate) fn hex_color(&mut self) {
        self.add_with_pattern(RuleKind::HexColor, Rule::hex_color(), HEX_COLOR);
    }

    /// Replaces a color picker's rule of its notation: `hex_color` with its pattern for `None`, or
    /// `rule`, of the kind [`RuleKind::Color`], for another notation.
    pub(crate) fn color(&mut self, rule: Option<Rule>) {
        self.rules
            .retain(|(kind, _)| !matches!(kind, Some(RuleKind::HexColor | RuleKind::Color)));
        self.patterns.retain(|pattern| pattern != HEX_COLOR);
        match rule {
            Some(rule) => self.add(RuleKind::Color, rule),
            None => self.hex_color(),
        }
    }

    /// Replaces the rule of the kind `kind`, if the field has one, with `rule`.
    pub(crate) fn replace(&mut self, kind: RuleKind, rule: Rule) {
        self.rules.retain(|(known, _)| *known != Some(kind));
        self.add(kind, rule);
    }

    pub(crate) fn input_mode(&mut self, mode: InputMode) {
        self.input_mode = Some(mode);
    }

    pub(crate) fn numeric(&mut self) {
        self.input_mode(InputMode::Decimal);
        self.add(RuleKind::Numeric, Rule::custom(Numeric::Decimal));
    }

    pub(crate) fn integer(&mut self) {
        self.input_mode(InputMode::Numeric);
        self.add(RuleKind::Integer, Rule::custom(Numeric::Integer));
    }

    /// Allows only the options, each a value as the browser sends it and its label, or with `list`,
    /// only lists of them, for a `Select` or a `Radio`, in place of the options that an earlier call
    /// allowed.
    pub(crate) fn one_of_options(&mut self, options: Vec<(String, String)>, list: bool) {
        let values = options.iter().map(|(value, _)| value.clone()).collect();
        self.choices = Some((options, list));
        let rule = (Some(RuleKind::OneOf), Rule::custom(OneOfOptions { values, list }));
        match self.options {
            Some(index) => self.rules[index] = rule,
            None => {
                self.options = Some(self.rules.len());
                self.rules.push(rule);
            }
        }
    }

    /// `base`, the JSON Schema of the field's value, with what its rules allow of it: their options in
    /// place of its values, each by its JSON value, then their lengths, patterns, formats and
    /// bounds. A pattern matches the whole value, as the rules' checks do.
    pub(crate) fn json_schema(&self, base: Schema) -> Schema {
        let mut schema = match &self.choices {
            Some((choices, list)) => {
                let kind = match list {
                    true => base.get("items").and_then(|items| Schema::try_from(items.clone()).ok()),
                    false => Some(base.clone()),
                };
                let kind = kind.as_ref().and_then(type_of).map(str::to_owned);
                let mut options = match choices.is_empty() {
                    true => Schema::try_from(serde_json::json!({ "enum": [] })).expect("an enum is a schema"),
                    false => one_of(
                        choices
                            .iter()
                            .map(|(text, label)| (typed(text, kind.as_deref()), label.clone())),
                    ),
                };
                if let Some(kind) = kind {
                    options.insert("type".into(), kind.into());
                }
                match list {
                    true => array_of(options),
                    false => options,
                }
            }
            None => base,
        };
        if let Some(max) = self.max_length {
            schema.insert("maxLength".into(), max.into());
        }
        if let Some(min) = self.min_length {
            schema.insert("minLength".into(), min.into());
        }
        let patterns: Vec<&String> = self.patterns.iter().chain(&self.json_patterns).collect();
        match &patterns[..] {
            [] => {}
            [pattern] => {
                schema.insert("pattern".into(), anchored(pattern).into());
            }
            patterns => {
                let all = patterns
                    .iter()
                    .map(|pattern| serde_json::json!({ "pattern": anchored(pattern) }))
                    .collect();
                schema.insert("allOf".into(), Value::Array(all));
            }
        }
        for (keyword, value) in &self.keywords {
            schema.insert(keyword.clone(), value.clone());
        }
        schema
    }

    /// `required` when `required` is set, then the declared rules, each with the message that
    /// `validation_message` gave its kind. `unique` isn't one of them: only the resource can build
    /// it, because it queries the model's table.
    pub(crate) fn rules(&self, required: bool) -> Vec<Rule> {
        required
            .then(|| self.required())
            .into_iter()
            .chain(self.rules.iter().map(|(kind, rule)| match kind {
                Some(kind) => self.with_message(*kind, rule.clone()),
                None => rule.clone(),
            }))
            .collect()
    }
}

/// Text that reads as a number, as Laravel's `numeric` and `integer` rules check it. laravel-rust
/// has no such constructors, and a text column keeps the input as text.
#[derive(Debug, Clone, Copy)]
pub(super) enum Numeric {
    Decimal,
    Integer,
}

impl ValidationRule for Numeric {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let valid = match (self, field.value.map(|value| (value.as_number(), value.as_str()))) {
            (_, None) => true,
            (Self::Decimal, Some((Some(number), _))) => number.as_f64().is_some(),
            (Self::Integer, Some((Some(number), _))) => number.as_i64().is_some() || number.as_u64().is_some(),
            (Self::Decimal, Some((_, Some(text)))) => text.trim().parse::<f64>().is_ok_and(f64::is_finite),
            (Self::Integer, Some((_, Some(text)))) => text.trim().parse::<i128>().is_ok(),
            _ => false,
        };
        match (valid, self) {
            (true, _) => Ok(()),
            (false, Self::Decimal) => Err(field.reject(Message::new("The :attribute field must be a number."))),
            (false, Self::Integer) => Err(field.reject(Message::new("The :attribute field must be an integer."))),
        }
    }
}

/// An IPv4 or an IPv6 address, as Laravel's `ipv4` and `ipv6` rules check it. laravel-rust's `ip`
/// takes either.
#[derive(Debug, Clone, Copy)]
pub(crate) enum IpVersion {
    /// An IPv4 address.
    V4,
    /// An IPv6 address.
    V6,
}

impl ValidationRule for IpVersion {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let text = field.value.filter(|value| !value.is_null()).map(InputValue::as_str);
        let valid = match (self, text) {
            (_, None) => true,
            (Self::V4, Some(Some(text))) => text.parse::<std::net::Ipv4Addr>().is_ok(),
            (Self::V6, Some(Some(text))) => text.parse::<std::net::Ipv6Addr>().is_ok(),
            _ => false,
        };
        match (valid, self) {
            (true, _) => Ok(()),
            (false, Self::V4) => Err(field.reject(Message::new("The :attribute field must be a valid IPv4 address."))),
            (false, Self::V6) => Err(field.reject(Message::new("The :attribute field must be a valid IPv6 address."))),
        }
    }
}

/// Allows only the options' values, or on a list column, only lists of them, with Laravel's `in`
/// message. `Rule::one_of` checks a single value only. The input compares as text, as the browser
/// sends it: `1` and `"1"` both choose the option `1`, and `true` the option `true`.
#[derive(Debug, Clone)]
struct OneOfOptions {
    values: Vec<String>,
    list: bool,
}

impl OneOfOptions {
    fn is_option(&self, value: &InputValue) -> bool {
        let text = match (value.as_str(), value.as_number(), value.as_bool()) {
            (Some(text), _, _) => text.to_owned(),
            (_, Some(number), _) => number.to_string(),
            (_, _, Some(boolean)) => boolean.to_string(),
            _ => return false,
        };
        self.values.contains(&text)
    }
}

impl ValidationRule for OneOfOptions {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let valid = match field.value.filter(|value| !value.is_null()) {
            None => true,
            Some(value) => match value.as_array() {
                Some(items) if self.list => items.iter().all(|item| self.is_option(item)),
                _ => !self.list && self.is_option(value),
            },
        };
        if valid {
            Ok(())
        } else {
            Err(field.reject(Message::new("The selected :attribute is invalid.")))
        }
    }
}
