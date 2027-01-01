mod check;
mod field_rules;
mod messages;
mod modifiers;
pub(crate) mod resource;
#[cfg(test)]
mod tests;
mod validate;

pub use self::check::SchemaError;
pub(crate) use self::field_rules::FieldRules;
pub(crate) use self::messages::{Wording, key_of, with_attribute, word};
pub(crate) use self::modifiers::{date_rules, text_rules};
#[cfg(test)]
pub(crate) use self::validate::locale_rules_in;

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
    /// `one_of`, and the options of a select, a radio or an icon picker.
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
    /// A phone input's check that the value is a number that it takes.
    Phone,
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
    /// A text input's `merge_tags`.
    MergeTags,
    /// A one-time code input's `length` in digits.
    Digits,
}

pub(crate) fn attribute(label: &str) -> String {
    let mut chars = label.chars();
    match (chars.next(), chars.next()) {
        (Some(first), second) if !second.is_some_and(char::is_uppercase) => {
            first.to_lowercase().chain(label[first.len_utf8()..].chars()).collect()
        }
        _ => label.to_owned(),
    }
}
