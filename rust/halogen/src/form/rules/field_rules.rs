use std::borrow::Cow;
use std::cmp::Ordering;
use std::slice;
use std::sync::Arc;

use laravel::numeric::Decimal;
use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};
use schemars::Schema;
use serde_json::{Map, Value};

use super::messages::{Wording, key_of, word};
use super::{RuleKind, attribute};
use crate::codes::{self, CodeOptions};
use crate::form::Operation;
use crate::form::fields::date_range_picker::Moment;
use crate::form::json_schema::{ULID, anchored, array_of, one_of, schema, type_of, typed};
use crate::i18n::Label;
use crate::icon_nodes;
use crate::schema::InputMode;

// `Rules` can't be read back or serialized (laravel/rust-framework#369), so the hints are kept beside the rules they
// mirror.
#[derive(Debug, Clone, Default)]
pub(crate) struct FieldRules {
    required_on: Vec<Operation>,
    text: bool,
    unique: bool,
    distinct: bool,
    // With the key of core's catalog that words the rule, for a rule of the framework.
    rules: Vec<(Option<RuleKind>, Option<&'static str>, StoredRule)>,
    messages: Vec<(RuleKind, Label)>,
    attribute: Option<Label>,
    max_length: Option<usize>,
    min_length: Option<usize>,
    // The lengths count the text of a rich editor's content, which its markup makes longer.
    markup: bool,
    patterns: Vec<String>,
    input_mode: Option<InputMode>,
    number: bool,
    day: bool,
    currency: Option<String>,
    minor_units: bool,
    options: Option<usize>,
    choices: Option<(Choices, bool)>,
    keywords: Map<String, Value>,
    json_patterns: Vec<String>,
    pub(super) each: Vec<(Option<&'static str>, Rule)>,
    invalid_patterns: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
enum Choices {
    Options(Vec<(String, Label)>),
    Codes(CodeOptions),
}

// Each matches the whole value, as the `regex` rule's check does.
const ALPHA: &str = r"^[\p{L}\p{M}]+$";
const ALPHA_NUM: &str = r"^[\p{L}\p{M}\p{N}]+$";
const ALPHA_DASH: &str = r"^[\p{L}\p{M}\p{N}_\-]+$";
pub(super) const UUID: &str = r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$";
const HEX_COLOR: &str = r"^#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$";

impl FieldRules {
    pub(crate) fn require_on(&mut self, operation: Operation) {
        if !self.required_on.contains(&operation) {
            self.required_on.push(operation);
        }
    }

    pub(crate) fn is_required_on(&self, operation: Operation) -> bool {
        self.required_on.contains(&operation)
    }

    pub(crate) fn takes_any_length(&self) -> bool {
        self.text && self.max_length.is_none()
    }

    pub(crate) fn max_length_hint(&self) -> Option<usize> {
        self.max_length
    }

    pub(crate) fn min_length_hint(&self) -> Option<usize> {
        self.min_length
    }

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

    /// Whether the field holds a number, which may travel as text.
    pub(crate) fn is_number(&self) -> bool {
        self.number
    }

    pub(crate) fn set_number(&mut self) {
        self.number = true;
    }

    /// Whether the field shows the day alone of the moment that its column holds.
    pub(crate) fn is_day(&self) -> bool {
        self.day
    }

    pub(crate) fn set_day(&mut self) {
        self.day = true;
    }

    pub(crate) fn currency_hint(&self) -> Option<&str> {
        self.currency.as_deref()
    }

    pub(crate) fn set_currency(&mut self, currency: String) {
        self.currency = Some(currency);
    }

    pub(crate) fn is_in_minor_units(&self) -> bool {
        self.minor_units
    }

    pub(crate) fn set_minor_units(&mut self) {
        self.minor_units = true;
    }

    /// The value is a text, of a number too where the field asks for one.
    pub(crate) fn text(&mut self) {
        self.text = true;
    }

    /// Whether `value` is of another type than the text that the field takes.
    pub(crate) fn is_mistyped(&self, value: Option<&Value>) -> bool {
        self.text && value.is_some_and(is_no_text)
    }

    /// Whether `value` lists what is of another type than the text that each item is.
    pub(crate) fn has_mistyped_item(&self, value: Option<&Value>) -> bool {
        let items = value.and_then(Value::as_array);
        !self.each.is_empty() && items.is_some_and(|items| items.iter().any(is_no_text))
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
        self.rules.push((Some(kind), key_of(kind), StoredRule::Built(rule)));
    }

    /// Adds a rule that compares the field's value with that of `other`.
    pub(crate) fn add_compared(&mut self, kind: RuleKind, other: &'static str, rule: impl Fn(&'static str) -> Rule) {
        self.rules
            .push((Some(kind), key_of(kind), StoredRule::Compared(other, rule(other))));
    }

    /// Adds a rule of Halogen's own, which words its failure itself.
    pub(crate) fn add_own(&mut self, kind: RuleKind, rule: Rule) {
        self.rules.push((Some(kind), None, StoredRule::Built(rule)));
    }

    /// Adds a rule that `build` makes for each request, from the message of `key` in its locale, or none for the
    /// field's public rules.
    pub(crate) fn add_scoped(
        &mut self,
        kind: RuleKind,
        key: &'static str,
        build: impl Fn(Option<String>) -> Rule + Send + Sync + 'static,
    ) {
        self.rules
            .push((Some(kind), Some(key), StoredRule::Scoped(Arc::new(build))));
    }

    /// Adds a framework's rule whose message `key` words, rather than its kind's.
    pub(crate) fn add_keyed(&mut self, kind: RuleKind, key: &'static str, rule: Rule) {
        self.rules.push((Some(kind), Some(key), StoredRule::Built(rule)));
    }

    pub(crate) fn add_with_keyword(&mut self, kind: RuleKind, rule: Rule, keyword: &str, value: Value) {
        self.json_keyword(keyword, value);
        self.replace(kind, rule);
    }

    pub(crate) fn json_keyword(&mut self, keyword: &str, value: Value) {
        self.keywords.insert(keyword.to_owned(), value);
    }

    pub(crate) fn add_with_json_pattern(&mut self, kind: RuleKind, rule: Rule, pattern: &str) {
        self.json_patterns.push(pattern.to_owned());
        self.add(kind, rule);
    }

    pub(crate) fn add_custom(&mut self, rule: Rule) {
        self.rules.push((None, None, StoredRule::Built(rule)));
    }

    /// Adds rules that each of the list's items passes, with the key of core's catalog that words
    /// each, for a framework's rule.
    pub(crate) fn add_each(&mut self, rules: impl IntoIterator<Item = (Option<&'static str>, Rule)>) {
        self.each.extend(rules);
    }

    pub(crate) fn each_rules(&self, wording: &Wording) -> Vec<Rule> {
        self.each
            .iter()
            .map(|(key, rule)| match key {
                Some(key) => rule.clone().message(wording.message(key)),
                None => rule.clone(),
            })
            .collect()
    }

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

    pub(crate) fn attribute(&self, label: &str) -> String {
        self.attribute.as_ref().map_or_else(|| attribute(label), Label::text)
    }

    /// `rule` with the field's message for `kind`, or else with `key`'s in the request's locale.
    // Without `wording`, a rule keeps the framework's message unless the field gives it its own.
    pub(crate) fn with_message(
        &self,
        kind: RuleKind,
        key: Option<&str>,
        rule: Rule,
        wording: Option<&Wording>,
    ) -> Rule {
        match (self.messages.iter().find(|(known, _)| *known == kind), key.zip(wording)) {
            (Some((_, message)), _) => rule.message(message.text()),
            (None, Some((key, wording))) => rule.message(wording.message(key)),
            (None, None) => rule,
        }
    }

    pub(crate) fn required(&self, wording: Option<&Wording>) -> Rule {
        self.with_message(
            RuleKind::Required,
            key_of(RuleKind::Required),
            Rule::required(),
            wording,
        )
    }

    pub(crate) fn max_length(&mut self, max: usize) {
        self.max_length = Some(max);
        self.replace(RuleKind::MaxLength, Rule::max_length(max));
    }

    pub(crate) fn min_length(&mut self, min: usize) {
        self.min_length = Some(min);
        self.replace(RuleKind::MinLength, Rule::min_length(min));
    }

    /// Limits the text of content that holds markup with `rule`, which counts it.
    pub(crate) fn content_length(&mut self, kind: RuleKind, limit: usize, rule: Rule) {
        self.markup = true;
        match kind {
            RuleKind::MinLength => self.min_length = Some(limit),
            _ => self.max_length = Some(limit),
        }
        self.replace(kind, rule);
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

    pub(crate) fn color(&mut self, rule: Option<Rule>) {
        self.rules
            .retain(|(kind, _, _)| !matches!(kind, Some(RuleKind::HexColor | RuleKind::Color)));
        self.patterns.retain(|pattern| pattern != HEX_COLOR);
        match rule {
            Some(rule) => self.add(RuleKind::Color, rule),
            None => self.hex_color(),
        }
    }

    pub(crate) fn replace(&mut self, kind: RuleKind, rule: Rule) {
        self.remove(kind);
        self.add(kind, rule);
    }

    pub(crate) fn remove(&mut self, kind: RuleKind) {
        self.rules.retain(|(known, _, _)| *known != Some(kind));
    }

    pub(crate) fn input_mode(&mut self, mode: InputMode) {
        self.input_mode = Some(mode);
    }

    pub(crate) fn numeric(&mut self) {
        self.set_number();
        self.input_mode(InputMode::Decimal);
        self.add(RuleKind::Numeric, Rule::custom(Numeric::Decimal));
    }

    pub(crate) fn integer(&mut self) {
        self.set_number();
        self.input_mode(InputMode::Numeric);
        self.add(RuleKind::Integer, Rule::custom(Numeric::Integer));
    }

    pub(crate) fn one_of_options(&mut self, options: Vec<(String, Label)>, list: bool) {
        let values = options.iter().map(|(value, _)| value.clone()).collect();
        self.one_of(Choices::Options(options), Allowed::Values(values), list);
    }

    pub(crate) fn one_of_codes(&mut self, codes: CodeOptions, list: bool) {
        self.one_of(Choices::Codes(codes.clone()), Allowed::Codes(codes), list);
    }

    /// Takes the names of `only`, or of every icon that something draws where it is empty.
    pub(crate) fn one_of_icons(&mut self, only: Vec<String>) {
        self.allow(Allowed::Icons(only), false);
    }

    /// Whether the field chooses among fixed options, codes or icons.
    pub(crate) fn is_choice(&self) -> bool {
        self.options.is_some()
    }

    /// Whether the field chooses one of fixed options or codes, none of which is an empty text.
    pub(crate) fn offers_no_empty_text(&self) -> bool {
        match &self.choices {
            Some((Choices::Options(options), false)) => options.iter().all(|(value, _)| !value.is_empty()),
            Some((Choices::Codes(_), false)) => true,
            _ => false,
        }
    }

    pub(crate) fn offers_empty_text(&self) -> bool {
        matches!(&self.choices, Some((Choices::Options(options), _)) if options.iter().any(|(value, _)| value.is_empty()))
    }

    /// The first choice of `value`, a default, that isn't among the field's fixed options or codes.
    pub(crate) fn unoffered(&self, value: &Value) -> Option<String> {
        let (choices, _) = self.choices.as_ref()?;
        let chosen = match value {
            Value::Null => &[],
            Value::Array(items) => &items[..],
            value => slice::from_ref(value),
        };
        let mut texts = chosen.iter().map(|value| match value {
            Value::String(text) => text.clone(),
            value => value.to_string(),
        });
        texts.find(|text| match choices {
            Choices::Options(options) => options.iter().all(|(value, _)| value != text),
            Choices::Codes(codes) => !codes.accepts(text),
        })
    }

    /// What the value is, where it is a code or an amount in minor units, for a program that fills it in.
    pub(crate) fn value_description(&self) -> Option<Cow<'static, str>> {
        if self.markup {
            let limits = match (self.min_length, self.max_length) {
                (Some(min), Some(max)) => format!("Between {min} and {max}"),
                (Some(min), None) => format!("At least {min}"),
                (None, max) => format!("At most {}", max?),
            };
            return Some(format!("{limits} characters of text, without the markup.").into());
        }
        match (&self.choices, self.minor_currency()) {
            (Some((Choices::Codes(codes), _)), _) => Some(codes.description().into()),
            (_, Some(currency)) => {
                let amount = codes::amount("1999", currency)?;
                Some(format!("An amount in the smallest unit of {currency}: 1999 is {amount}.").into())
            }
            _ => None,
        }
    }

    fn minor_currency(&self) -> Option<&str> {
        self.currency.as_deref().filter(|_| self.minor_units)
    }

    // The message of a bound of an amount in minor units, which says the bound as the amount that the input shows.
    fn amount_message(
        &self,
        kind: RuleKind,
        key: Option<&str>,
        rule: &StoredRule,
        wording: Option<&Wording>,
        others: Option<&Others<'_>>,
    ) -> Option<String> {
        let currency = self.minor_currency()?;
        let (placeholder, limit) = match (kind, rule) {
            (RuleKind::MinValue, _) => (":min", self.keywords.get("minimum")?),
            (RuleKind::MaxValue, _) => (":max", self.keywords.get("maximum")?),
            (RuleKind::MultipleOf, _) => (":value", self.keywords.get("multipleOf")?),
            (_, StoredRule::Compared(other, _)) => (":value", others?.input.get(*other)?),
            _ => return None,
        };
        let amount = match limit {
            Value::String(text) => codes::amount(text.trim(), currency),
            limit => codes::amount(&limit.to_string(), currency),
        }?;
        let own = self.messages.iter().find(|(known, _)| *known == kind);
        let message = match own {
            Some((_, message)) => message.text(),
            None => wording?.message(key?),
        };
        Some(message.replace(placeholder, &amount))
    }

    fn one_of(&mut self, choices: Choices, allowed: Allowed, list: bool) {
        self.choices = Some((choices, list));
        self.allow(allowed, list);
    }

    fn allow(&mut self, allowed: Allowed, list: bool) {
        let rule = (
            Some(RuleKind::OneOf),
            key_of(RuleKind::OneOf),
            StoredRule::Choice(OneOf {
                allowed,
                kept: Vec::new(),
                list,
            }),
        );
        match self.options {
            Some(index) => self.rules[index] = rule,
            None => {
                self.options = Some(self.rules.len());
                self.rules.push(rule);
            }
        }
    }

    // `disabled` is what `disabled_options_with` keeps the user from choosing.
    pub(crate) fn json_schema(&self, base: Schema, disabled: &[String]) -> Schema {
        let mut schema = match &self.choices {
            Some((Choices::Codes(codes), list)) => match codes.only() {
                Some(only) => {
                    let codes = schema(serde_json::json!({ "type": "string", "enum": only }));
                    if *list { array_of(codes) } else { codes }
                }
                None => base,
            },
            Some((Choices::Options(choices), list)) => {
                let kind = if *list {
                    base.get("items").and_then(|items| Schema::try_from(items.clone()).ok())
                } else {
                    Some(base.clone())
                };
                let kind = kind.as_ref().and_then(type_of).map(str::to_owned);
                let choices: Vec<_> = choices.iter().filter(|(text, _)| !disabled.contains(text)).collect();
                let mut options = if choices.is_empty() {
                    Schema::try_from(serde_json::json!({ "enum": [] })).expect("an enum is a schema")
                } else {
                    one_of(
                        choices
                            .iter()
                            .map(|(text, label)| (typed(text, kind.as_deref()), label.text())),
                    )
                };
                if let Some(kind) = kind {
                    options.insert("type".into(), kind.into());
                }
                if *list { array_of(options) } else { options }
            }
            None => base,
        };
        if let Some(max) = self.max_length.filter(|_| !self.markup) {
            schema.insert("maxLength".into(), max.into());
        }
        if let Some(min) = self.min_length.filter(|_| !self.markup) {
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

    // `unique` isn't one of them: only the resource can build it, because it queries the model's table. `kept` is what
    // the record holds of a choice field, which an edit may write again whatever the options are.
    pub(crate) fn rules(
        &self,
        required: bool,
        wording: Option<&Wording>,
        others: Option<&Others<'_>>,
        kept: &[String],
    ) -> Vec<Rule> {
        required
            .then(|| self.required(wording))
            .into_iter()
            .chain(self.rules.iter().map(|(kind, key, rule)| match (kind, rule) {
                (Some(kind @ (RuleKind::Same | RuleKind::Different)), StoredRule::Compared(other, _))
                    if self.is_number() && others.is_some_and(|others| others.numbers.contains(other)) =>
                {
                    let is_same = *kind == RuleKind::Same;
                    self.with_message(*kind, *key, Rule::custom(SameNumber { other, is_same }), wording)
                }
                (Some(kind), StoredRule::Compared(other, _))
                    if self.is_day() || others.is_some_and(|others| others.days.contains(other)) =>
                {
                    let rule = ComparedDays {
                        kind: *kind,
                        other,
                        is_day: self.is_day(),
                        is_other_day: others.is_some_and(|others| others.days.contains(other)),
                    };
                    self.with_message(*kind, *key, Rule::custom(rule), wording)
                }
                (Some(kind), stored @ (StoredRule::Built(rule) | StoredRule::Compared(_, rule))) => {
                    match self.amount_message(*kind, *key, stored, wording, others) {
                        Some(message) => rule.clone().message(message),
                        None => self.with_message(*kind, *key, rule.clone(), wording),
                    }
                }
                (Some(kind), StoredRule::Choice(one_of)) => {
                    let one_of = OneOf {
                        kept: kept.to_vec(),
                        ..one_of.clone()
                    };
                    self.with_message(*kind, *key, Rule::custom(one_of), wording)
                }
                // The catalog's message comes before the scope, so that the scope's own wins.
                (Some(kind), StoredRule::Scoped(build)) => {
                    let rule = build(key.zip(wording).map(|(key, wording)| wording.message(key)));
                    self.with_message(*kind, None, rule, wording)
                }
                (None, rule) => rule.build(None),
            }))
            .collect()
    }
}

fn is_no_text(value: &Value) -> bool {
    !value.is_null() && !value.is_string()
}

/// What a rule reads of the form's other fields.
pub(crate) struct Others<'a> {
    pub(crate) input: &'a Map<String, Value>,
    /// The names of those that hold a number.
    pub(crate) numbers: Vec<&'static str>,
    /// The names of those that show the day alone of a moment.
    pub(crate) days: Vec<&'static str>,
}

// A rule as the field built it, or one that a scope builds for each request, after the message in its locale.
#[derive(Clone)]
pub(crate) enum StoredRule {
    Built(Rule),
    // With the name of the field that it compares with.
    Compared(&'static str, Rule),
    Scoped(Arc<dyn Fn(Option<String>) -> Rule + Send + Sync>),
    Choice(OneOf),
}

impl StoredRule {
    fn build(&self, message: Option<String>) -> Rule {
        match self {
            Self::Built(rule) | Self::Compared(_, rule) => rule.clone(),
            Self::Scoped(build) => build(message),
            Self::Choice(one_of) => Rule::custom(one_of.clone()),
        }
    }
}

impl std::fmt::Debug for StoredRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Built(rule) | Self::Compared(_, rule) => rule.fmt(f),
            Self::Scoped(_) => f.write_str("Scoped"),
            Self::Choice(one_of) => one_of.fmt(f),
        }
    }
}

// laravel-rust has no constructors of Laravel's `numeric` and `integer`, and a text column keeps the input as text.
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
            (false, Self::Decimal) => Err(field.reject(Message::new(word("validation.numeric").await))),
            (false, Self::Integer) => Err(field.reject(Message::new(word("validation.integer").await))),
        }
    }
}

// laravel-rust's `same` and `different` compare untyped input as it was sent, and a decimal travels as a number or as
// text.
#[derive(Debug, Clone, Copy)]
struct SameNumber {
    other: &'static str,
    is_same: bool,
}

impl ValidationRule for SameNumber {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let other = field.get(self.other);
        if other.is_none() && !self.is_same {
            return Ok(());
        }
        let is_same = match (field.value.and_then(decimal), other.and_then(decimal)) {
            (Some(own), Some(other)) => own == other,
            _ => field.value.filter(|value| !value.is_null()) == other.filter(|value| !value.is_null()),
        };
        if is_same == self.is_same {
            return Ok(());
        }
        let key = if self.is_same {
            "validation.same"
        } else {
            "validation.different"
        };
        Err(field.reject(Message::new(word(key).await).with("other", field.other_label(self.other))))
    }
}

fn decimal(value: &InputValue) -> Option<Decimal> {
    match value.as_number() {
        Some(number) => number.as_str().parse().ok(),
        None => value.as_str()?.trim().parse().ok(),
    }
}

// The framework compares the moments, and a stored one may have a time behind its day.
#[derive(Debug, Clone, Copy)]
struct ComparedDays {
    kind: RuleKind,
    other: &'static str,
    is_day: bool,
    is_other_day: bool,
}

impl ValidationRule for ComparedDays {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let other = field.get(self.other);
        if other.is_none() && self.kind == RuleKind::Different {
            return Ok(());
        }
        let moment = |value: Option<&InputValue>| value?.as_str().and_then(Moment::of);
        let order = moment(field.value)
            .zip(moment(other))
            .map(|(own, other)| own.compared(self.is_day).cmp(&other.compared(self.is_other_day)));
        let is_same = || match order {
            Some(order) => order.is_eq(),
            None => field.value.filter(|value| !value.is_null()) == other.filter(|value| !value.is_null()),
        };
        let (passes, key, placeholder) = match self.kind {
            RuleKind::Same => (is_same(), "validation.same", "other"),
            RuleKind::Different => (!is_same(), "validation.different", "other"),
            RuleKind::After => (order.is_some_and(Ordering::is_gt), "validation.after", "date"),
            RuleKind::AfterOrEqual => (order.is_some_and(Ordering::is_ge), "validation.after_or_equal", "date"),
            RuleKind::Before => (order.is_some_and(Ordering::is_lt), "validation.before", "date"),
            _ => (order.is_some_and(Ordering::is_le), "validation.before_or_equal", "date"),
        };
        if passes {
            return Ok(());
        }
        Err(field.reject(Message::new(word(key).await).with(placeholder, field.other_label(self.other))))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct OneOf {
    allowed: Allowed,
    kept: Vec<String>,
    list: bool,
}

#[derive(Debug, Clone)]
enum Allowed {
    Values(Vec<String>),
    Codes(CodeOptions),
    Icons(Vec<String>),
}

impl OneOf {
    fn is_option(&self, value: &InputValue) -> bool {
        let text = match (value.as_str(), value.as_number(), value.as_bool()) {
            (Some(text), _, _) => text.to_owned(),
            (_, Some(number), _) => number.to_string(),
            (_, _, Some(boolean)) => boolean.to_string(),
            _ => return false,
        };
        self.kept.contains(&text)
            || match &self.allowed {
                Allowed::Values(values) => values.contains(&text),
                Allowed::Codes(codes) => codes.accepts(&text),
                Allowed::Icons(only) if only.is_empty() => icon_nodes::is_drawn(&text),
                Allowed::Icons(only) => only.contains(&text),
            }
    }
}

impl ValidationRule for OneOf {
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
            Err(field.reject(Message::new(word("validation.in").await)))
        }
    }

    // The framework skips any other rule on a text of spaces.
    fn implicit(&self) -> bool {
        true
    }
}
