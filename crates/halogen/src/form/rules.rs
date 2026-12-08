//! Validation declared on form fields: the `laravel::validation::Rule`s each field contributes for
//! its column, the hints that let the browser check some of them first, and the check a form must
//! pass when the panel boots.

use std::error::Error;
use std::fmt;

use laravel::validation::{self, InputValue, InvalidInput, Message, Rule, RuleError, Rules, ValidationRule};
use serde_json::{Map, Value};

use crate::schema::InputMode;

use super::expr::{FieldStates, condition_cycle};
use super::{Field, FieldAccess, Form, Operation};

/// A rule that a field's modifiers add, whose message [`validation_message`] replaces, as in
/// `validation_message(RuleKind::Unique, "This slug is taken.")`. A rule added with `rule(..)` has
/// no kind: give it its message with `Rule::message`.
///
/// [`validation_message`]: crate::form::TextInput::validation_message
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RuleKind {
    /// `required`, `required_on`, `required_when` and `required_if`, and the value a create needs
    /// for a column that the model requires.
    Required,
    /// `unique`.
    Unique,
    /// `max_length`.
    MaxLength,
    /// `min_length`.
    MinLength,
    /// `regex` and `tel`.
    Regex,
    /// `not_regex`.
    NotRegex,
    /// `starts_with`.
    StartsWith,
    /// `ends_with`.
    EndsWith,
    /// `doesnt_start_with`.
    DoesntStartWith,
    /// `doesnt_end_with`.
    DoesntEndWith,
    /// `ascii`.
    Ascii,
    /// `ulid`.
    Ulid,
    /// `mac_address`.
    MacAddress,
    /// `ipv4`.
    Ipv4,
    /// `ipv6`.
    Ipv6,
    /// `email`.
    Email,
    /// `url`.
    Url,
    /// `numeric`.
    Numeric,
    /// `integer`.
    Integer,
    /// `min_value`.
    MinValue,
    /// `max_value`.
    MaxValue,
    /// `multiple_of`.
    MultipleOf,
    /// `one_of`, and the options of a select or a radio.
    OneOf,
    /// A multiple select's or a repeater's `min_items`.
    MinItems,
    /// A multiple select's or a repeater's `max_items`.
    MaxItems,
    /// `not_one_of`.
    NotOneOf,
    /// `alpha`.
    Alpha,
    /// `alpha_num`.
    AlphaNum,
    /// `alpha_dash`.
    AlphaDash,
    /// `uuid`.
    Uuid,
    /// `ip`.
    Ip,
    /// `json`.
    Json,
    /// `hex_color`.
    HexColor,
    /// A color picker's `format` other than hex.
    Color,
    /// `confirmed`.
    Confirmed,
    /// `same`.
    Same,
    /// `different`.
    Different,
    /// `exists_in` and `exists_in_where`.
    Exists,
    /// `gt`.
    Gt,
    /// `gte`.
    Gte,
    /// `lt`.
    Lt,
    /// `lte`.
    Lte,
    /// The date pickers' check that the value is a date.
    Date,
    /// `min_date`.
    MinDate,
    /// `max_date`.
    MaxDate,
    /// `after`.
    After,
    /// `after_or_equal`.
    AfterOrEqual,
    /// `before`.
    Before,
    /// `before_or_equal`.
    BeforeOrEqual,
    /// `after_date`.
    AfterDate,
    /// `before_date`.
    BeforeDate,
    /// `accepted`.
    Accepted,
    /// `declined`.
    Declined,
    /// `prohibited`.
    Prohibited,
    /// `prohibited_if`.
    ProhibitedIf,
    /// `prohibited_unless`.
    ProhibitedUnless,
    /// `prohibits`.
    Prohibits,
    /// A date picker's `disabled_dates`.
    DisabledDates,
    /// A time picker's `min_time`.
    MinTime,
    /// A time picker's `max_time`.
    MaxTime,
    /// A slider's bounds.
    SliderBounds,
    /// A one-time code input's `length` in digits.
    Digits,
}

/// What validates one field: whether it is required and unique, its rules in the order they were
/// declared with their kinds, the messages and the name that replace the rules' own, and the client
/// hints for the rules, which the field's schema carries. `Rules` can't be read back or serialized
/// (laravel/rust-framework#369), so the hints are kept beside the rules they mirror.
#[derive(Debug, Clone, Default)]
pub(crate) struct FieldRules {
    required_on: Vec<Operation>,
    unique: bool,
    /// Whether each item of the list that holds the field must hold a value of its own.
    distinct: bool,
    rules: Vec<(Option<RuleKind>, Rule)>,
    messages: Vec<(RuleKind, String)>,
    attribute: Option<String>,
    max_length: Option<usize>,
    min_length: Option<usize>,
    patterns: Vec<String>,
    input_mode: Option<InputMode>,
    /// Where `rules` holds the options' rule, which new options replace.
    options: Option<usize>,
    /// The rules of each item of a list, such as a tags input's `tag_rules`.
    each: Vec<Rule>,
    /// The `regex` patterns that don't compile, with why, which [`Form::check`] reports.
    invalid_patterns: Vec<(String, String)>,
}

/// The patterns that the browser checks a value against for the text rules that have one. Each
/// matches the whole value, as the `regex` rule's check does.
const ALPHA: &str = r"[\p{L}\p{M}]+";
const ALPHA_NUM: &str = r"[\p{L}\p{M}\p{N}]+";
const ALPHA_DASH: &str = r"[\p{L}\p{M}\p{N}_\-]+";
const UUID: &str = r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}";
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

    /// Adds a rule of the kind `kind`.
    pub(crate) fn add(&mut self, kind: RuleKind, rule: Rule) {
        self.rules.push((Some(kind), rule));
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

    pub(crate) fn set_message(&mut self, kind: RuleKind, message: String) {
        self.messages.retain(|(known, _)| *known != kind);
        self.messages.push((kind, message));
    }

    pub(crate) fn set_attribute(&mut self, attribute: String) {
        self.attribute = Some(attribute);
    }

    /// The name that messages give the field labelled `label`: its `validation_attribute`, or else
    /// the label as [`attribute`] words it.
    pub(crate) fn attribute(&self, label: &str) -> String {
        self.attribute.clone().unwrap_or_else(|| attribute(label))
    }

    /// `rule`, of the kind `kind`, with the message that `validation_message` gave the kind.
    pub(crate) fn with_message(&self, kind: RuleKind, rule: Rule) -> Rule {
        match self.messages.iter().find(|(known, _)| *known == kind) {
            Some((_, message)) => rule.message(message.clone()),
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

    /// Allows only the options' `values`, or with `list`, only lists of them, for a `Select` or a
    /// `Radio`, in place of the options that an earlier call allowed.
    pub(crate) fn one_of_options(&mut self, values: Vec<String>, list: bool) {
        let rule = (Some(RuleKind::OneOf), Rule::custom(OneOfOptions { values, list }));
        match self.options {
            Some(index) => self.rules[index] = rule,
            None => {
                self.options = Some(self.rules.len());
                self.rules.push(rule);
            }
        }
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
enum Numeric {
    Decimal,
    Integer,
}

impl ValidationRule for Numeric {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let valid = match (self, field.value) {
            (_, None) => true,
            (Self::Decimal, Some(InputValue::Number(number))) => number.as_f64().is_some(),
            (Self::Integer, Some(InputValue::Number(number))) => number.as_i64().is_some() || number.as_u64().is_some(),
            (Self::Decimal, Some(InputValue::String(text))) => text.trim().parse::<f64>().is_ok_and(f64::is_finite),
            (Self::Integer, Some(InputValue::String(text))) => text.trim().parse::<i128>().is_ok(),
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
        let valid = match (self, field.value) {
            (_, None | Some(InputValue::Null)) => true,
            (Self::V4, Some(InputValue::String(text))) => text.parse::<std::net::Ipv4Addr>().is_ok(),
            (Self::V6, Some(InputValue::String(text))) => text.parse::<std::net::Ipv6Addr>().is_ok(),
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
        let text = match value {
            InputValue::String(text) => text.clone(),
            InputValue::Number(number) => number.to_string(),
            InputValue::Bool(boolean) => boolean.to_string(),
            _ => return false,
        };
        self.values.contains(&text)
    }
}

impl ValidationRule for OneOfOptions {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let valid = match field.value {
            None | Some(InputValue::Null) => true,
            Some(InputValue::Array(items)) if self.list => items.iter().all(|item| self.is_option(item)),
            Some(value) => !self.list && self.is_option(value),
        };
        if valid {
            Ok(())
        } else {
            Err(field.reject(Message::new("The selected :attribute is invalid.")))
        }
    }
}

/// Gives a text field the rules on its length and format, each with its client hint. A field over
/// more than text, written `text_rules!($ty<V, ..> where V: Text)`, gets them for text columns only.
macro_rules! text_rules {
    ($ty:ident $(<$($p:ident),+> where $v:ident: $bound:path)?) => {
        impl<M $($(, $p)+)?> $ty<M $($(, $p)+)?> {
            /// Allows at most `max` characters.
            pub fn max_length(mut self, max: usize) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().max_length(max);
                self
            }

            /// Requires at least `min` characters, when a value is given.
            pub fn min_length(mut self, min: usize) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().min_length(min);
                self
            }

            /// Requires exactly `length` characters, when a value is given.
            pub fn length(self, length: usize) -> Self
            $(where $v: $bound)?
            {
                self.min_length(length).max_length(length)
            }

            /// Requires a value that matches `pattern`. The browser checks the whole value against
            /// the same pattern, so anchor it, as in `^[a-z0-9]+(?:-[a-z0-9]+)*$`, for both to agree.
            /// The browser compiles it with JavaScript's `v` flag, which rejects some patterns Rust
            /// accepts, such as an unescaped `-` at the end of a class: write `[a-z\-]`.
            ///
            /// A pattern that isn't a valid regex keeps the panel from booting.
            pub fn regex(mut self, pattern: &str) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().regex(pattern);
                self
            }

            /// Requires letters only, of any script, as Laravel's `alpha` does. The browser checks
            /// it too.
            pub fn alpha(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().alpha();
                self
            }

            /// Requires letters and digits only, of any script. The browser checks it too.
            pub fn alpha_num(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().alpha_num();
                self
            }

            /// Requires letters, digits, dashes and underscores only, of any script. The browser
            /// checks it too.
            pub fn alpha_dash(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().alpha_dash();
                self
            }

            /// Requires a UUID, such as `7c9e6679-7425-40de-944b-e07fc1f90ae7`. The browser checks
            /// it too.
            pub fn uuid(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().uuid();
                self
            }

            /// Rejects a value that matches `pattern`, as Laravel's `not_regex` does.
            ///
            /// A pattern that isn't a valid regex keeps the panel from booting.
            pub fn not_regex(mut self, pattern: &str) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().not_regex(pattern);
                self
            }

            /// Requires a value that starts with one of `prefixes`, as in
            /// `starts_with(["https://", "rtmps://"])`.
            pub fn starts_with(mut self, prefixes: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::StartsWith,
                    ::laravel::validation::Rule::starts_with(prefixes),
                );
                self
            }

            /// Requires a value that ends with one of `suffixes`.
            pub fn ends_with(mut self, suffixes: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::EndsWith,
                    ::laravel::validation::Rule::ends_with(suffixes),
                );
                self
            }

            /// Rejects a value that starts with one of `prefixes`.
            pub fn doesnt_start_with(mut self, prefixes: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::DoesntStartWith,
                    ::laravel::validation::Rule::doesnt_start_with(prefixes),
                );
                self
            }

            /// Rejects a value that ends with one of `suffixes`.
            pub fn doesnt_end_with(mut self, suffixes: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::DoesntEndWith,
                    ::laravel::validation::Rule::doesnt_end_with(suffixes),
                );
                self
            }

            /// Requires ASCII characters only.
            pub fn ascii(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add($crate::form::RuleKind::Ascii, ::laravel::validation::Rule::ascii());
                self
            }

            /// Requires a ULID, such as `01ARZ3NDEKTSV4RRFFQ69G5FAV`.
            pub fn ulid(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add($crate::form::RuleKind::Ulid, ::laravel::validation::Rule::ulid());
                self
            }

            /// Requires a MAC address, such as `00:1A:2B:3C:4D:5E`.
            pub fn mac_address(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field
                    .rules_mut()
                    .add($crate::form::RuleKind::MacAddress, ::laravel::validation::Rule::mac_address());
                self
            }

            /// Requires an IPv4 address.
            pub fn ipv4(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::Ipv4,
                    ::laravel::validation::Rule::custom($crate::form::rules::IpVersion::V4),
                );
                self
            }

            /// Requires an IPv6 address.
            pub fn ipv6(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::Ipv6,
                    ::laravel::validation::Rule::custom($crate::form::rules::IpVersion::V6),
                );
                self
            }

            /// Requires an IPv4 or IPv6 address.
            pub fn ip(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add($crate::form::RuleKind::Ip, ::laravel::validation::Rule::ip());
                self
            }

            /// Requires valid JSON text.
            pub fn json(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().add($crate::form::RuleKind::Json, ::laravel::validation::Rule::json());
                self
            }

            /// Requires a color such as `#f59e0b`: a `#` and 3, 4, 6 or 8 hexadecimal digits. The
            /// browser checks it too.
            pub fn hex_color(mut self) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().hex_color();
                self
            }

            /// Allows only one of `values`, as Laravel's `in` does (`in` is a Rust keyword, and
            /// laravel-rust names the rule `one_of` too). A `Select` or a `Radio` checks its options
            /// without it.
            pub fn one_of(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field
                    .rules_mut()
                    .add($crate::form::RuleKind::OneOf, ::laravel::validation::Rule::one_of(values));
                self
            }

            /// Rejects each of `values`, as Laravel's `not_in` does.
            pub fn not_one_of(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self
            $(where $v: $bound)?
            {
                self.field
                    .rules_mut()
                    .add($crate::form::RuleKind::NotOneOf, ::laravel::validation::Rule::not_one_of(values));
                self
            }
        }
    };
}

pub(crate) use text_rules;

/// Gives a date field the rules that compare its date with another date field's, written
/// `date_rules!($ty<V, ..> where V: DateTime)`. The other field must be on the form, for the input
/// to hold its value.
macro_rules! date_rules {
    ($ty:ident <$($p:ident),+> where $v:ident: $bound:path) => {
        impl<M, $($p),+> $ty<M, $($p),+> where $v: $bound {
            /// Requires a date after `column`'s, as in
            /// `DateTimePicker::new(Event::ends_at).after(Event::starts_at)`.
            pub fn after<C>(mut self, column: C) -> Self
            where
                C: $crate::ModelColumn<M>,
                C::Value: $bound,
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::After,
                    ::laravel::validation::Rule::after(column.name()),
                );
                self
            }

            /// Requires a date after or equal to `column`'s.
            pub fn after_or_equal<C>(mut self, column: C) -> Self
            where
                C: $crate::ModelColumn<M>,
                C::Value: $bound,
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::AfterOrEqual,
                    ::laravel::validation::Rule::after_or_equal(column.name()),
                );
                self
            }

            /// Requires a date before `column`'s.
            pub fn before<C>(mut self, column: C) -> Self
            where
                C: $crate::ModelColumn<M>,
                C::Value: $bound,
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::Before,
                    ::laravel::validation::Rule::before(column.name()),
                );
                self
            }

            /// Requires a date before or equal to `column`'s.
            pub fn before_or_equal<C>(mut self, column: C) -> Self
            where
                C: $crate::ModelColumn<M>,
                C::Value: $bound,
            {
                self.field.rules_mut().add(
                    $crate::form::RuleKind::BeforeOrEqual,
                    ::laravel::validation::Rule::before_or_equal(column.name()),
                );
                self
            }
        }
    };
}

pub(crate) use date_rules;

/// The rules of a resource's `fn rules`, typed by the columns they check.
pub(crate) mod resource {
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
}

impl<M: 'static> Form<M> {
    /// `operation`'s rules without the fields' conditions.
    #[cfg(test)]
    pub(crate) fn rules<R: Into<Rule>>(&self, operation: Operation, unique: impl FnMut(&'static str) -> R) -> Rules {
        self.extend_rules(Rules::new(), operation, &FieldStates::default(), unique)
    }

    /// `rules`, followed by the rules of every field that `operation`'s page shows, labelled as the
    /// form labels the field, over the fields' `states`: a field that a condition hides or disables
    /// has none, and one that `required_when` requires is required. `unique` builds the `unique`
    /// rule of a column, such as `Rule::unique(Post::slug).ignore(post.id)` for `"slug"`: only the
    /// resource can, because `halogen` builds without a database. On edit it must ignore the record
    /// being edited, so that the record can keep its own value.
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

    /// Validates `operation`'s input, with the fields' conditions and each repeater item's own rules,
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
    /// `input`. The conditions see the values the page starts with for the fields that the input
    /// leaves out: on create, their `default`, which the create also writes, and on edit, their
    /// value in `record`, which the edit doesn't write back. A field that the page shows disabled
    /// or read-only, or that the user's `access` locks, submits nothing, whatever the input holds.
    /// `imported` is empty, except for a row of an import, which names the columns it writes: an
    /// import writes them even when the page shows them disabled or read-only, as a column that only
    /// an import sets, and its update writes nothing else, so that the record keeps what the file
    /// lacks.
    /// Fails with a `422` on the fields whose conditions never settle, and before anything, with a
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
                errors.add(name, format!("The {label} field's conditions never settle."));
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

    /// Checks that the form can be submitted, when the panel boots:
    ///
    /// - The conditions that hide or disable its fields don't read one another in a cycle, as in
    ///   `TextInput::new(Post::title).disabled_when(field(Post::title).filled())`: they could never
    ///   settle which fields the form submits.
    /// - Each field's `regex` pattern compiles.
    /// - A create can't leave out a column in `required`, the columns that the model requires a
    ///   create to set, such as those its `META` marks `required`: not an `Option`, not `#[default]`,
    ///   and neither the key nor a timestamp. Each field of such a column must be required on create,
    ///   or have a `default` or `default_with`, so that the create page asks for a value that the INSERT would otherwise
    ///   fail without, unless another field of the column, such as a
    ///   [`Hidden::fill_on_create`](crate::form::Hidden::fill_on_create), gives it one. A field hidden, disabled or read-only on create isn't written there, and
    ///   neither is one that a condition or a policy method can hide or lock, so its `default` only
    ///   states that a `creating` hook gives the column a value.
    pub fn check(&self, required: &[&str]) -> Result<(), SchemaError> {
        let fields: Vec<&Field> = self.fields().collect();
        if let Some(cycle) = condition_cycle(&fields) {
            return Err(SchemaError::ConditionCycle(cycle));
        }
        for field in &fields {
            if let Some((pattern, error)) = field.field_rules().invalid_pattern() {
                return Err(SchemaError::InvalidRegex {
                    field: [field.name()],
                    pattern: pattern.clone(),
                    error: error.clone(),
                });
            }
            if let Some(names) = field.upload().and_then(|upload| upload.names_field())
                && !fields.iter().any(|other| other.name() == names)
            {
                return Err(SchemaError::MissingFileNames {
                    field: [field.name()],
                    names,
                });
            }
        }
        // A column that one of its fields gives a value without the user, such as a
        // `Hidden::fill_on_create` beside a select that the create page hides, needs no other.
        let given: Vec<&str> = fields
            .iter()
            .filter(|field| field.has_default())
            .map(|field| field.name())
            .collect();
        let fields: Vec<_> = fields
            .into_iter()
            .filter(|field| required.contains(&field.name()) && !given.contains(&field.name()))
            .filter(|field| field.can_be_left_out() || !field.is_required_on(Operation::Create))
            .map(Field::name)
            .collect();
        if fields.is_empty() {
            Ok(())
        } else {
            Err(SchemaError::RequiredColumns(fields))
        }
    }
}

/// A form that [`Form::check`] rejects.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SchemaError {
    /// A create could submit the form without these fields, whose columns have to have a value.
    RequiredColumns(Vec<&'static str>),
    /// The conditions that hide or disable these fields read one another in a cycle: each field's
    /// read the next one's value, and the last one's the first's.
    ConditionCycle(Vec<&'static str>),
    /// The field's `regex` pattern doesn't compile.
    InvalidRegex {
        /// The field.
        field: [&'static str; 1],
        /// The pattern.
        pattern: String,
        /// Why it doesn't compile.
        error: String,
    },
    /// The file field keeps its files' names in a column that no field of the form writes.
    MissingFileNames {
        /// The file field.
        field: [&'static str; 1],
        /// The column of the names.
        names: &'static str,
    },
}

impl SchemaError {
    /// The fields at fault.
    pub fn fields(&self) -> &[&'static str] {
        match self {
            Self::RequiredColumns(fields) | Self::ConditionCycle(fields) => fields,
            Self::InvalidRegex { field, .. } | Self::MissingFileNames { field, .. } => field,
        }
    }
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = |fields: &[&str], separator| {
            fields
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(separator)
        };
        match self {
            Self::RequiredColumns(fields) => write!(
                f,
                "a create could leave out {}, whose column the model requires: show the field on create, with no \
                 condition that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, \
                 give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or \
                 `#[default]`",
                names(fields, ", ")
            ),
            Self::ConditionCycle(fields) => write!(
                f,
                "the conditions that hide or disable {} read one another in a cycle ({} → `{}`), so the form could \
                 never settle which fields it submits: a field's `visible_when`, `hidden_when` and `disabled_when` \
                 can't read the field itself, nor a field whose own conditions read it",
                names(fields, ", "),
                names(fields, " → "),
                fields[0]
            ),
            Self::InvalidRegex { field, pattern, error } => {
                write!(f, "`{}` has an invalid regex `{pattern}`: {error}", field[0])
            }
            Self::MissingFileNames { field, names } => write!(
                f,
                "`{}` keeps its files' names in `{names}`, which no field of the form writes: add \
                 `Hidden::new(..)` of that column beside it",
                field[0]
            ),
        }
    }
}

impl Error for SchemaError {}

/// How messages name a field: its label, lowercased as Filament does, except for an acronym such
/// as "ID".
pub(crate) fn attribute(label: &str) -> String {
    let mut chars = label.chars();
    match (chars.next(), chars.next()) {
        (Some(first), second) if !second.is_some_and(char::is_uppercase) => {
            first.to_lowercase().chain(label[first.len_utf8()..].chars()).collect()
        }
        _ => label.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::http::StatusCode;
    use laravel::validation::{InvalidInput, ValidationError};
    use serde_json::json;

    use super::*;
    use crate::form::{Checkbox, DateTimePicker, Select, TextInput, Textarea, Toggle, field};
    use crate::model_column::ModelColumn;
    use crate::model_column::fixtures::Post;

    /// Runs a future that never waits, as validation without database rules doesn't.
    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn input(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    fn no_unique(_: &'static str) -> Rule {
        unreachable!("no field is unique")
    }

    fn errors(form: &Form<Post>, operation: Operation, value: Value) -> Vec<(String, Vec<String>)> {
        let Err(error) = ready(form.rules(operation, no_unique).validate(&input(value))) else {
            return Vec::new();
        };
        let ValidationError::Invalid(invalid) = error else {
            panic!("validation failed to run: {error:?}");
        };
        invalid.errors().clone().into_iter().collect()
    }

    fn form() -> Form<Post> {
        Form::new().components((
            TextInput::new(Post::TITLE).required().max_length(10),
            Textarea::new(Post::BODY).min_length(3),
            TextInput::new(Post::SECRET).password().required_on(Operation::Create),
            Toggle::new(Post::PUBLISHED),
        ))
    }

    #[test]
    fn modifiers_contribute_rules_in_order() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE)
            .required()
            .email()
            .length(5)
            .rule(Rule::alpha()),));
        let rules = form.fields().next().unwrap().rules();
        let debug = |rule: &Rule| format!("{rule:?}");
        assert_eq!(
            rules.iter().map(debug).collect::<Vec<_>>(),
            [
                Rule::required(),
                Rule::email(),
                Rule::min_length(5),
                Rule::max_length(5),
                Rule::alpha()
            ]
            .iter()
            .map(debug)
            .collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_resources_rules_compare_values_of_their_columns_type() {
        let rules: Rules = resource::Rules::<Post>::new()
            .field(Post::ID, [resource::Rule::one_of([7])])
            .field(Post::BODY, [resource::Rule::not_one_of([String::from("spam")])])
            .field(Post::TITLE, [Rule::max_length(3).into()])
            .into();
        let check = |value: Value| match ready(rules.validate(&input(value))) {
            Ok(()) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().keys().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        };
        assert_eq!(
            check(json!({ "id": 7, "body": "ham", "title": "Hi" })),
            Vec::<String>::new()
        );
        assert_eq!(
            check(json!({ "id": 8, "body": "spam", "title": "Hello" })),
            ["id", "body", "title"]
        );
    }

    #[test]
    fn required_on_applies_to_one_operation() {
        let form = form();
        let secret = form.fields().nth(2).unwrap();
        assert!(secret.is_required_on(Operation::Create));
        assert!(!secret.is_required_on(Operation::Edit));
        assert!(!secret.is_required());
        assert_eq!(secret.rules_on(Operation::Create).len(), 1);
        assert!(secret.rules_on(Operation::Edit).is_empty());
    }

    #[test]
    fn a_create_validates_every_shown_field_with_labels() {
        let errors = errors(
            &form(),
            Operation::Create,
            json!({ "title": "far too long a title", "body": "ab" }),
        );
        assert_eq!(
            errors,
            [
                (
                    "title".to_owned(),
                    vec!["The title field must not be greater than 10 characters.".to_owned()]
                ),
                (
                    "body".to_owned(),
                    vec!["The body field must be at least 3 characters.".to_owned()]
                ),
                ("secret".to_owned(), vec!["The secret field is required.".to_owned()]),
            ]
        );
    }

    #[test]
    fn an_edit_skips_what_it_does_not_require_and_nullable_fields_take_null() {
        assert!(errors(&form(), Operation::Edit, json!({ "title": "Hello", "body": null })).is_empty());
        assert_eq!(errors(&form(), Operation::Edit, json!({ "title": "" }))[0].0, "title");
    }

    #[test]
    fn hidden_fields_are_not_validated() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).required().hidden_on(Operation::Edit),));
        assert!(errors(&form, Operation::Edit, json!({})).is_empty());
        assert_eq!(errors(&form, Operation::Create, json!({})).len(), 1);
    }

    fn validated(form: &Form<Post>, operation: Operation, value: Value) -> Result<Value, Vec<String>> {
        match ready(form.validate(operation, input(value), None, no_unique)) {
            Ok(written) => Ok(Value::Object(written)),
            Err(error) => Err(error
                .downcast_ref::<InvalidInput>()
                .expect("an error bag")
                .errors()
                .keys()
                .cloned()
                .collect()),
        }
    }

    #[test]
    fn a_field_that_a_condition_hides_is_neither_validated_nor_written() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            DateTimePicker::new(Post::PUBLISHED_AT)
                .required()
                .visible_when(field(Post::PUBLISHED).is_true()),
        ));
        for operation in [Operation::Create, Operation::Edit] {
            assert_eq!(
                validated(
                    &form,
                    operation,
                    json!({ "published": false, "published_at": "not a date" })
                ),
                Ok(json!({ "published": false })),
            );
        }
        assert_eq!(
            validated(&form, Operation::Edit, json!({ "published": true })),
            Err(vec!["published_at".to_owned()])
        );
        assert_eq!(
            validated(
                &form,
                Operation::Edit,
                json!({ "published": true, "published_at": "2026-12-02T10:00:00Z" })
            ),
            Ok(json!({ "published": true, "published_at": "2026-12-02T10:00:00Z" })),
        );
        assert_eq!(
            errors(&form, Operation::Edit, json!({})).len(),
            1,
            "the rules alone leave conditions out"
        );
    }

    #[test]
    fn required_when_and_disabled_when_apply_on_the_server() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Textarea::new(Post::BODY).required_when(field(Post::TITLE).eq("Draft").not()),
            TextInput::new(Post::SECRET)
                .password()
                .required()
                .disabled_when(field(Post::TITLE).is_in(["Draft", "Locked"])),
        ));
        assert_eq!(
            validated(&form, Operation::Edit, json!({ "title": "Hello" })),
            Err(vec!["body".to_owned(), "secret".to_owned()])
        );
        assert_eq!(
            validated(
                &form,
                Operation::Edit,
                json!({ "title": "Draft", "secret": "hunter22" })
            ),
            Ok(json!({ "title": "Draft" })),
            "a disabled field submits nothing"
        );
        assert_eq!(
            validated(&form, Operation::Edit, json!({ "title": "Locked", "body": " " })),
            Err(vec!["body".to_owned()])
        );
    }

    #[test]
    fn a_create_doesnt_default_a_field_that_a_condition_hides() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Toggle::new(Post::PUBLISHED).hidden_when(field(Post::TITLE).filled()),
        ));
        assert_eq!(
            validated(&form, Operation::Create, json!({ "title": "Hello", "published": true })),
            Ok(json!({ "title": "Hello" }))
        );
        assert_eq!(
            validated(&form, Operation::Create, json!({})),
            Ok(json!({ "published": false }))
        );
    }

    #[test]
    fn a_create_applies_defaults_before_the_conditions() {
        let locked = Form::<Post>::new().components((
            Select::new(Post::BODY)
                .options([("open", "Open"), ("locked", "Locked")])
                .default("locked"),
            TextInput::new(Post::TITLE).disabled_when(field(Post::BODY).eq("locked")),
        ));
        assert_eq!(
            validated(&locked, Operation::Create, json!({ "title": "Sneaked in" })),
            Ok(json!({ "body": "locked" })),
            "the default locks the title, as it does on the create page"
        );
        assert_eq!(
            validated(&locked, Operation::Create, json!({ "body": "open", "title": "Hello" })),
            Ok(json!({ "body": "open", "title": "Hello" }))
        );
        assert_eq!(
            validated(&locked, Operation::Edit, json!({ "title": "Hello" })),
            Ok(json!({ "title": "Hello" })),
            "an edit doesn't default what it leaves out"
        );

        let published = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED).default(true),
            DateTimePicker::new(Post::PUBLISHED_AT).required_when(field(Post::PUBLISHED).is_true()),
        ));
        assert_eq!(
            validated(&published, Operation::Create, json!({})),
            Err(vec!["published_at".to_owned()])
        );
        assert_eq!(
            validated(
                &published,
                Operation::Create,
                json!({ "published_at": "2026-12-02T10:00:00Z" })
            ),
            Ok(json!({ "published": true, "published_at": "2026-12-02T10:00:00Z" }))
        );
        assert_eq!(
            validated(&published, Operation::Create, json!({ "published": false })),
            Ok(json!({ "published": false }))
        );
    }

    #[test]
    fn an_edit_applies_the_records_values_before_the_conditions() {
        let form = Form::<Post>::new().components((
            Select::new(Post::BODY)
                .options([("open", "Open"), ("locked", "Locked")])
                .default("open"),
            TextInput::new(Post::TITLE).disabled_when(field(Post::BODY).eq("locked")),
            Toggle::new(Post::PUBLISHED),
            DateTimePicker::new(Post::PUBLISHED_AT).required_when(field(Post::PUBLISHED).is_true()),
        ));
        let edit = |value, record| match ready(form.validate(
            Operation::Edit,
            input(value),
            Some(&input(record)),
            no_unique,
        )) {
            Ok(written) => Ok(Value::Object(written)),
            Err(error) => Err(error
                .downcast_ref::<InvalidInput>()
                .expect("an error bag")
                .errors()
                .keys()
                .cloned()
                .collect::<Vec<_>>()),
        };
        let locked = json!({ "body": "locked", "title": "Kept", "published": false, "published_at": null });
        assert_eq!(
            edit(json!({ "title": "Sneaked in" }), locked.clone()),
            Ok(json!({})),
            "the stored value locks the title, and isn't written back"
        );
        assert_eq!(
            edit(json!({ "body": "open", "title": "Hello" }), locked),
            Ok(json!({ "body": "open", "title": "Hello" })),
            "a submitted value wins over the stored one"
        );
        let published = json!({ "body": "open", "title": "Live", "published": true, "published_at": null });
        assert_eq!(
            edit(json!({ "title": "Live" }), published.clone()),
            Err(vec!["published_at".to_owned()])
        );
        assert_eq!(
            edit(
                json!({ "title": "Live", "published_at": "2026-12-02T10:00:00Z" }),
                published
            ),
            Ok(json!({ "title": "Live", "published_at": "2026-12-02T10:00:00Z" }))
        );
        assert_eq!(
            ready(form.validate(
                Operation::Create,
                Map::new(),
                Some(&input(json!({ "body": "locked" }))),
                no_unique
            ))
            .map(Value::Object)
            .unwrap(),
            json!({ "body": "open", "published": false }),
            "a create starts from the defaults"
        );
    }

    #[test]
    fn a_create_with_conditions_that_never_settle_is_rejected() {
        let form = Form::<Post>::new().components((
            Select::new(Post::BODY).options([("a", "A")]).default("a"),
            TextInput::new(Post::TITLE).hidden_when(field(Post::TITLE).filled()),
        ));
        assert_eq!(
            validated(&form, Operation::Create, json!({ "title": "Hello" })),
            Err(vec!["title".to_owned()])
        );
        assert_eq!(form.check(&[]), Err(SchemaError::ConditionCycle(vec!["title"])));
    }

    #[test]
    fn numeric_and_integer_accept_numbers_as_text() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).numeric(),
            TextInput::new(Post::SECRET).integer(),
        ));
        for (title, secret) in [
            (json!("1.5"), json!("-42")),
            (json!(" 1e3 "), json!(7)),
            (json!(2.5), json!("+3")),
        ] {
            assert!(errors(&form, Operation::Edit, json!({ "title": title, "secret": secret })).is_empty());
        }
        let invalid = errors(&form, Operation::Edit, json!({ "title": "NaN", "secret": "1.5" }));
        assert_eq!(
            invalid,
            [
                ("title".to_owned(), vec!["The title field must be a number.".to_owned()]),
                (
                    "secret".to_owned(),
                    vec!["The secret field must be an integer.".to_owned()]
                ),
            ]
        );
        assert_eq!(errors(&form, Operation::Edit, json!({ "secret": 1.5 })).len(), 1);
    }

    #[test]
    fn regex_and_tel_and_url_check_the_format() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).regex("^[a-z-]+$"),
            TextInput::new(Post::BODY).url(),
            TextInput::new(Post::SECRET).tel(),
        ));
        assert!(
            errors(
                &form,
                Operation::Edit,
                json!({ "title": "a-slug", "body": "https://example.com", "secret": "(555) 010-0000" })
            )
            .is_empty()
        );
        let invalid = errors(
            &form,
            Operation::Edit,
            json!({ "title": "Not a slug", "body": "nope", "secret": "call me" }),
        );
        assert_eq!(
            invalid.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(),
            ["title", "body", "secret"]
        );
    }

    #[test]
    fn an_invalid_regex_keeps_the_form_from_booting() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).regex("("),));
        let error = form.check(&[]).unwrap_err();
        assert_eq!(error.fields(), ["title"]);
        assert!(
            error.to_string().starts_with("`title` has an invalid regex `(`: "),
            "{error}"
        );
    }

    #[test]
    fn unique_fields_get_the_resources_rule() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).required().unique(),));
        assert!(form.fields().next().unwrap().is_unique());
        let mut columns = Vec::new();
        let rules = form.rules(Operation::Edit, |column| {
            columns.push(column);
            Rule::alpha().message("The :attribute has already been taken.")
        });
        assert_eq!(columns, ["title"]);
        assert!(ready(rules.validate(&input(json!({ "title": "free" })))).is_ok());
        let Err(ValidationError::Invalid(invalid)) = ready(rules.validate(&input(json!({ "title": "taken1" })))) else {
            panic!("the stand-in unique rule rejects digits");
        };
        assert_eq!(invalid.errors()["title"], ["The title has already been taken."]);
    }

    #[test]
    fn validating_returns_the_written_input_or_a_422() {
        fn is_send<T: Send>(_: T) {}
        let form = form();
        is_send(form.validate(Operation::Edit, Map::new(), None, |_| Rule::alpha()));
        let written = ready(form.validate(
            Operation::Create,
            input(json!({ "title": "Hello", "secret": "hunter22", "id": 7 })),
            None,
            no_unique,
        ))
        .unwrap();
        assert_eq!(
            Value::Object(written),
            json!({ "title": "Hello", "secret": "hunter22", "published": false })
        );

        let edited = ready(form.validate(
            Operation::Edit,
            input(json!({ "title": "Hello", "secret": "" })),
            None,
            no_unique,
        ))
        .unwrap();
        assert_eq!(Value::Object(edited), json!({ "title": "Hello" }));

        let error =
            ready(form.validate(Operation::Create, input(json!({ "title": "" })), None, no_unique)).unwrap_err();
        assert_eq!(error.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let invalid = error.downcast_ref::<InvalidInput>().expect("an error bag");
        assert_eq!(
            invalid.errors().keys().map(String::as_str).collect::<Vec<_>>(),
            ["title", "secret"]
        );
    }

    #[test]
    fn a_required_column_must_be_required_on_create() {
        let required = ["title", "secret", "id"];
        assert_eq!(form().check(&required), Ok(()));
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            TextInput::new(Post::SECRET)
                .password()
                .required()
                .hidden_on(Operation::Create),
            TextInput::new(Post::SECRET).password().required_on(Operation::Edit),
            Textarea::new(Post::BODY),
            DateTimePicker::new(Post::CREATED_AT),
            DateTimePicker::new(Post::PUBLISHED_AT),
            Select::new(Post::ID),
            Select::new(Post::FEATURED),
            Toggle::new(Post::PUBLISHED),
        ));
        let error = form.check(&required).unwrap_err();
        assert_eq!(error.fields(), ["title", "secret", "secret", "id"]);
        assert!(
            error
                .to_string()
                .starts_with("a create could leave out `title`, `secret`")
        );
        let defaulted = Form::<Post>::new().components((TextInput::new(Post::TITLE).default("Untitled"),));
        assert_eq!(defaulted.check(&required), Ok(()));
        let conditional = Form::<Post>::new().components((
            TextInput::new(Post::TITLE)
                .required()
                .disabled_when(field(Post::BODY).filled()),
            TextInput::new(Post::SECRET)
                .required()
                .required_when(field(Post::BODY).filled()),
        ));
        assert_eq!(conditional.check(&required).unwrap_err().fields(), ["title"]);
        let cycle = Form::<Post>::new().components((
            TextInput::new(Post::TITLE)
                .required()
                .visible_when(field(Post::BODY).filled()),
            Textarea::new(Post::BODY).disabled_when(field(Post::TITLE).eq("Locked")),
        ));
        let error = cycle.check(&required).unwrap_err();
        assert_eq!(error, SchemaError::ConditionCycle(vec!["title", "body"]));
        assert_eq!(
            error.to_string(),
            "the conditions that hide or disable `title`, `body` read one another in a cycle (`title` → `body` → \
             `title`), so the form could never settle which fields it submits: a field's `visible_when`, \
             `hidden_when` and `disabled_when` can't read the field itself, nor a field whose own conditions read it"
        );
        let unchecked =
            Form::<Post>::new().components((TextInput::new(Post::TITLE), DateTimePicker::new(Post::CREATED_AT)));
        assert_eq!(
            unchecked.check(&["secret"]),
            Ok(()),
            "a `#[default]` column or a timestamp needn't be required"
        );
    }

    #[test]
    fn client_hints_are_in_the_schema() {
        let schema = serde_json::to_value(
            Form::<Post>::new()
                .components((
                    TextInput::new(Post::TITLE)
                        .required()
                        .max_length(255)
                        .min_length(3)
                        .regex("^[a-z]+$"),
                    TextInput::new(Post::SECRET).password().required_on(Operation::Create),
                    TextInput::new(Post::BODY).numeric(),
                    TextInput::new(Post::BODY).integer(),
                    TextInput::new(Post::BODY).email(),
                    Toggle::new(Post::PUBLISHED).default(true),
                ))
                .to_schema(),
        )
        .unwrap();
        let components = &schema["components"];
        assert_eq!(
            components[0],
            json!({
                "component": "TextInput",
                "name": "title",
                "label": "Title",
                "required": true,
                "maxLength": 255,
                "minLength": 3,
                "pattern": "^[a-z]+$",
            })
        );
        assert_eq!(components[1]["required"], json!(false));
        assert_eq!(components[1]["requiredOn"], json!(["create"]));
        assert_eq!(components[2]["inputMode"], json!("decimal"));
        assert_eq!(components[3]["inputMode"], json!("numeric"));
        assert_eq!(components[4]["type"], json!("email"));
        assert_eq!(components[5]["default"], json!(true));
    }

    /// The messages of `value`'s errors on `operation`, by field.
    fn messages(form: &Form<Post>, operation: Operation, value: Value) -> Vec<(String, Vec<String>)> {
        match ready(form.validate(operation, input(value), None, no_unique)) {
            Ok(_) => Vec::new(),
            Err(error) => error
                .downcast_ref::<InvalidInput>()
                .expect("an error bag")
                .errors()
                .clone()
                .into_iter()
                .collect(),
        }
    }

    /// An extra input of the post's resource, as `#[halogen::resource(.., input = ..)]` implements it.
    struct SecretConfirmation;

    impl ModelColumn<Post> for SecretConfirmation {
        type Value = String;

        fn name(&self) -> &'static str {
            "secret_confirmation"
        }

        fn is_extra_input(&self) -> bool {
            true
        }
    }

    #[test]
    fn an_extra_input_is_validated_but_never_written_nor_shown_on_the_view_page() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::SECRET).password().confirmed(),
            TextInput::new(SecretConfirmation).password(),
        ));
        let confirmation = form.fields().nth(1).unwrap();
        assert!(confirmation.is_extra_input() && !form.fields().next().unwrap().is_extra_input());
        assert!(confirmation.is_hidden_on(Operation::View) && !confirmation.is_hidden_on(Operation::Edit));
        assert_eq!(form.writable(Operation::Create), ["secret"]);

        assert_eq!(
            messages(
                &form,
                Operation::Create,
                json!({ "secret": "hunter22", "secret_confirmation": "hunter2" })
            ),
            [(
                "secret".to_owned(),
                vec!["The secret field confirmation does not match.".to_owned()]
            )]
        );
        assert_eq!(
            validated(
                &form,
                Operation::Create,
                json!({ "secret": "hunter22", "secret_confirmation": "hunter22" })
            ),
            Ok(json!({ "secret": "hunter22", "secret_confirmation": "hunter22" })),
        );
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(schema["components"][1]["name"], json!("secret_confirmation"));
        assert_eq!(schema["components"][1]["type"], json!("password"));
    }

    #[test]
    fn text_is_trimmed_and_stripped_before_it_is_validated_but_a_password_is_kept_as_typed() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).required(),
            Textarea::new(Post::BODY).strip_characters(["*"]),
            TextInput::new(Post::SECRET).password(),
        ));
        assert_eq!(
            validated(&form, Operation::Create, json!({ "title": " \t ", "secret": " s " })),
            Err(vec!["title".to_owned()]),
            "a title of whitespace alone is still missing"
        );
        assert_eq!(
            validated(
                &form,
                Operation::Create,
                json!({ "title": " Rust ", "body": " ** ", "secret": " s " })
            ),
            Ok(json!({ "title": "Rust", "body": null, "secret": " s " })),
        );
        let kept =
            Form::<Post>::new().components((TextInput::new(Post::TITLE).without_trim().strip_characters([",", "."]),));
        assert_eq!(
            validated(&kept, Operation::Create, json!({ "title": " 1,000.5 " })),
            Ok(json!({ "title": " 10005 " })),
        );
    }

    #[test]
    fn a_field_dehydrated_when_hidden_keeps_its_value_while_a_condition_hides_it() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            DateTimePicker::new(Post::PUBLISHED_AT)
                .required()
                .visible_when(field(Post::PUBLISHED).is_true())
                .dehydrated_when_hidden(),
        ));
        assert_eq!(
            validated(&form, Operation::Edit, json!({ "published": false })),
            Err(vec!["published_at".to_owned()])
        );
        assert_eq!(
            validated(
                &form,
                Operation::Edit,
                json!({ "published": false, "published_at": "2026-12-02T10:00:00Z" })
            ),
            Ok(json!({ "published": false, "published_at": "2026-12-02T10:00:00Z" })),
        );
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(schema["components"][1]["dehydratedWhenHidden"], json!(true));
    }

    #[test]
    fn cross_field_rules_compare_with_other_fields() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).same(Post::BODY),
            Textarea::new(Post::BODY)
                .required_if(Post::TITLE, "Draft")
                .prohibited_if(Post::PUBLISHED, true),
            Toggle::new(Post::PUBLISHED),
            TextInput::new(Post::VIEWS).gt(Post::RATING).multiple_of(5),
            TextInput::new(Post::RATING),
            DateTimePicker::new(Post::PUBLISHED_AT).after(Post::CREATED_AT),
            DateTimePicker::new(Post::CREATED_AT),
        ));
        let fields = |value| {
            messages(&form, Operation::Create, value)
                .into_iter()
                .map(|(field, _)| field)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            fields(json!({
                "title": "Draft",
                "published": false,
                "views": 10,
                "rating": 4.5,
                "published_at": "2026-12-01T00:00:00Z",
                "created_at": "2026-12-02T00:00:00Z",
            })),
            ["title", "body", "published_at"]
        );
        assert_eq!(
            fields(json!({ "title": "Post", "body": "Hello", "published": true, "views": 3, "rating": 4.5 })),
            ["title", "body", "views"]
        );
        assert!(
            fields(json!({
                "title": "Hello",
                "body": "Hello",
                "published": false,
                "views": 10,
                "rating": 4.5,
                "published_at": "2026-12-03T00:00:00Z",
                "created_at": "2026-12-02T00:00:00Z",
            }))
            .is_empty()
        );

        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(
            schema["components"][1]["requiredWhen"],
            json!({ "op": "eq", "field": "title", "value": "Draft" })
        );
        assert_eq!(schema["components"][3]["step"], json!(5));
    }

    #[test]
    fn required_if_adds_to_required_when() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Textarea::new(Post::BODY)
                .required_when(field(Post::TITLE).eq("Draft"))
                .required_if(Post::TITLE, "Review")
                .required_if(Post::TITLE, "Final"),
        ));
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(schema["components"][1]["requiredWhen"]["op"], json!("or"));
        assert_eq!(
            schema["components"][1]["requiredWhen"]["exprs"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        for title in ["Draft", "Review", "Final"] {
            assert_eq!(
                errors(&form, Operation::Create, json!({ "title": title })).len(),
                0,
                "rules alone"
            );
            assert_eq!(
                validated(&form, Operation::Create, json!({ "title": title })),
                Err(vec!["body".to_owned()])
            );
        }
        assert!(validated(&form, Operation::Create, json!({ "title": "Other" })).is_ok());
    }

    #[test]
    fn required_unless_with_without_and_if_accepted_read_the_other_fields() {
        let form =
            |body| Form::<Post>::new().components((TextInput::new(Post::TITLE), Toggle::new(Post::PUBLISHED), body));
        let body = || Err(vec!["body".to_owned()]);
        let check = |form: &Form<Post>, title: &str, published: bool| {
            validated(
                form,
                Operation::Create,
                json!({ "title": title, "published": published }),
            )
            .map(|_| ())
        };

        let unless = form(Textarea::new(Post::BODY).required_unless(Post::TITLE, "Draft"));
        assert_eq!(check(&unless, "Launch", false), body());
        assert_eq!(check(&unless, "Draft", false), Ok(()));

        let with = form(Textarea::new(Post::BODY).required_with(Post::TITLE));
        assert_eq!(check(&with, "Launch", false), body());
        assert_eq!(check(&with, "", false), Ok(()));

        let without = form(Textarea::new(Post::BODY).required_without(Post::TITLE));
        assert_eq!(check(&without, "", false), body());
        assert_eq!(check(&without, "Launch", false), Ok(()));

        let accepted = form(Textarea::new(Post::BODY).required_if_accepted(Post::PUBLISHED));
        assert_eq!(check(&accepted, "Launch", true), body());
        assert_eq!(check(&accepted, "Launch", false), Ok(()));

        let schema = |form: &Form<Post>| {
            serde_json::to_value(form.to_schema()).unwrap()["components"][2]["requiredWhen"].clone()
        };
        assert_eq!(schema(&with), json!({ "op": "filled", "field": "title" }));
        assert_eq!(
            schema(&without),
            json!({ "op": "not", "expr": { "op": "filled", "field": "title" } })
        );
        assert_eq!(schema(&accepted), json!({ "op": "isTrue", "field": "published" }));
    }

    #[test]
    fn prefix_format_and_comparison_rules_check_as_laravels_do() {
        let fields = |form: &Form<Post>, value| {
            errors(form, Operation::Create, value)
                .into_iter()
                .map(|(field, _)| field)
                .collect::<Vec<_>>()
        };

        let stream = Form::<Post>::new().components((
            TextInput::new(Post::TITLE)
                .starts_with(["https://", "rtmps://"])
                .doesnt_end_with(["/"])
                .not_regex(r"\s"),
            Textarea::new(Post::BODY).ends_with([".md"]).doesnt_start_with(["_"]),
        ));
        assert!(
            fields(
                &stream,
                json!({ "title": "rtmps://live.theforge.test/key", "body": "notes.md" })
            )
            .is_empty()
        );
        assert_eq!(fields(&stream, json!({ "title": "rtmp://live/" })), ["title"]);
        assert_eq!(fields(&stream, json!({ "title": "https://a b" })), ["title"]);
        assert_eq!(fields(&stream, json!({ "body": "_notes.md" })), ["body"]);
        assert_eq!(fields(&stream, json!({ "body": "notes.txt" })), ["body"]);

        let formats = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).ascii().different(Post::BODY),
            Textarea::new(Post::BODY).ulid(),
        ));
        assert!(
            fields(
                &formats,
                json!({ "title": "Forge", "body": "01ARZ3NDEKTSV4RRFFQ69G5FAV" })
            )
            .is_empty()
        );
        assert_eq!(
            fields(&formats, json!({ "title": "Tiếng Việt", "body": "not a ulid" })),
            ["title", "body"]
        );
        assert_eq!(
            fields(
                &formats,
                json!({ "title": "01ARZ3NDEKTSV4RRFFQ69G5FAV", "body": "01ARZ3NDEKTSV4RRFFQ69G5FAV" })
            ),
            ["title"]
        );

        let addresses = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).mac_address(),
            Textarea::new(Post::BODY).ipv4(),
        ));
        assert!(
            fields(
                &addresses,
                json!({ "title": "00:1A:2B:3C:4D:5E", "body": "203.0.113.7" })
            )
            .is_empty()
        );
        assert_eq!(
            errors(
                &addresses,
                Operation::Create,
                json!({ "title": "00:1A", "body": "2001:db8::1" })
            ),
            [
                (
                    "title".to_owned(),
                    vec!["The title field must be a valid MAC address.".to_owned()]
                ),
                (
                    "body".to_owned(),
                    vec!["The body field must be a valid IPv4 address.".to_owned()]
                ),
            ]
        );
        let ipv6 = Form::<Post>::new().components((Textarea::new(Post::BODY).ipv6(),));
        assert!(fields(&ipv6, json!({ "body": "2001:db8::1" })).is_empty());
        assert_eq!(
            errors(&ipv6, Operation::Create, json!({ "body": "203.0.113.7" }))[0].1,
            ["The body field must be a valid IPv6 address."]
        );
    }

    #[test]
    fn an_invalid_not_regex_keeps_the_form_from_booting() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).not_regex("["),));
        assert_eq!(form.check(&[]).unwrap_err().fields(), ["title"]);
    }

    #[test]
    fn exists_in_takes_the_columns_rule_and_its_scope() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::VIEWS).exists_in(Post::ID),
            TextInput::new(Post::TITLE).exists_in_where(Post::ID, |rule| rule.message("No such post.")),
        ));
        assert!(errors(&form, Operation::Create, json!({ "views": 1, "title": "2" })).is_empty());
        assert_eq!(
            errors(&form, Operation::Create, json!({ "views": 3, "title": "4" })),
            [
                ("views".to_owned(), vec!["The selected views is invalid.".to_owned()]),
                ("title".to_owned(), vec!["No such post.".to_owned()]),
            ]
        );
    }

    #[test]
    #[should_panic(expected = "a character count shows under the input: give it to `below_content`")]
    fn a_character_count_goes_under_the_input() {
        let _ = TextInput::new(Post::TITLE).after_label(crate::form::Slot::character_count());
    }

    #[test]
    fn text_rules_check_the_format_and_give_the_browser_their_patterns() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE)
                .alpha_dash()
                .one_of(["draft-1", "draft-2", "é_3"]),
            TextInput::new(Post::BODY).hex_color(),
        ));
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(schema["components"][0]["pattern"], json!(r"[\p{L}\p{M}\p{N}_\-]+"));
        assert_eq!(
            schema["components"][1]["pattern"],
            json!("#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})")
        );
        assert_eq!(
            errors(&form, Operation::Create, json!({ "title": "é_3", "body": "#f59e0b" })).len(),
            0
        );
        assert_eq!(
            errors(
                &form,
                Operation::Create,
                json!({ "title": "draft 3", "body": "f59e0b" })
            ),
            [
                (
                    "title".to_owned(),
                    vec![
                        "The title field must only contain letters, numbers, dashes, and underscores.".to_owned(),
                        "The selected title is invalid.".to_owned(),
                    ]
                ),
                (
                    "body".to_owned(),
                    vec!["The body field must be a valid hexadecimal color.".to_owned()]
                ),
            ]
        );
        let json = Form::<Post>::new().components((Textarea::new(Post::BODY).json(),));
        assert_eq!(errors(&json, Operation::Create, json!({ "body": "[1, 2]" })).len(), 0);
        assert_eq!(
            errors(&json, Operation::Create, json!({ "body": "[1, 2" }))[0].1,
            ["The body field must be a valid JSON string."]
        );

        let several = Form::<Post>::new().components((TextInput::new(Post::TITLE)
            .uuid()
            .regex("^[0-9a-f-]+$")
            .not_one_of(["00000000-0000-0000-0000-000000000000"]),));
        let schema = serde_json::to_value(several.to_schema()).unwrap();
        assert_eq!(
            schema["components"][0]["pattern"],
            json!(format!("(?=(?:{UUID})$)(?=(?:^[0-9a-f-]+$)$).*"))
        );
        assert_eq!(
            errors(
                &several,
                Operation::Create,
                json!({ "title": "00000000-0000-0000-0000-000000000000" })
            )[0]
            .1,
            ["The selected title is invalid."]
        );
    }

    #[test]
    fn validation_messages_and_attributes_replace_the_rules_own() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE)
                .required()
                .max_length(5)
                .unique()
                .validation_attribute("headline")
                .validation_message(RuleKind::MaxLength, "Keep the :attribute under :max characters.")
                .validation_message(RuleKind::Unique, "Another post has this :attribute."),
            TextInput::new(Post::VIEWS).validation_message(RuleKind::Integer, "Whole :attribute only."),
            Checkbox::new(Post::PUBLISHED)
                .accepted()
                .validation_message(RuleKind::Accepted, "Publish it."),
        ));
        let errors = |value| {
            let unique = |_| Rule::custom(Taken);
            let Err(ValidationError::Invalid(invalid)) =
                ready(form.rules(Operation::Create, unique).validate(&input(value)))
            else {
                panic!("the input is invalid");
            };
            invalid.errors().clone().into_iter().collect::<Vec<_>>()
        };
        assert_eq!(
            errors(json!({ "views": 1.5, "published": false })),
            [
                ("title".to_owned(), vec!["The headline field is required.".to_owned()]),
                ("views".to_owned(), vec!["Whole views only.".to_owned()]),
                ("published".to_owned(), vec!["Publish it.".to_owned()]),
            ]
        );
        assert_eq!(
            errors(json!({ "title": "Far too long", "published": true }))[0].1,
            [
                "Keep the headline under 5 characters.",
                "Another post has this headline.",
            ]
        );
    }

    /// A `unique` rule that every value fails, as one that finds the value taken.
    #[derive(Debug, Clone, Copy)]
    struct Taken;

    impl ValidationRule for Taken {
        async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
            Err(field.reject(Message::new("The :attribute has already been taken.")))
        }
    }

    #[test]
    fn unique_where_changes_the_columns_unique_rule() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).unique_where(|rule| format!("{rule} where team_id = 7")),
            TextInput::new(Post::BODY).unique(),
        ));
        let [title, body] = [0, 1].map(|index| form.fields().nth(index).unwrap());
        assert!(title.is_unique() && body.is_unique());
        assert_eq!(title.modify_unique("unique".to_owned()), "unique where team_id = 7");
        assert_eq!(title.modify_unique(7), 7, "a rule of another type is left as it is");
        assert_eq!(body.modify_unique("unique".to_owned()), "unique");
    }

    #[test]
    fn labels_name_the_field_in_messages() {
        assert_eq!(attribute("Published at"), "published at");
        assert_eq!(attribute("ID"), "ID");
        assert_eq!(attribute("É"), "é");
        assert_eq!(attribute(""), "");
    }
}
