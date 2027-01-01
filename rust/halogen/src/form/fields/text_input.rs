use std::marker::PhantomData;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use laravel::numeric::Decimal;
use laravel::validation::Rule;
use serde::Serialize;
use serde_json::{Number, Value};

use crate::form::fields::rich_editor::{merge_tag_name, merge_tags_schema};
use crate::form::rules::text_rules;
use crate::form::{DefaultWith, Field, FormValue, Parent, RuleKind, derived, field, trimmed};
use crate::i18n::Label;
use crate::model_column::{Marker, ModelColumn, Numeric, Text, TextInputValue};
use crate::rich_content::KnownMergeTags;
use crate::schema::{self, Autocapitalize, Autocomplete, Icon, InputMode, TextInputType};

/// A single-line input, bound to a text, password hash, number, `Decimal` or IP address column (see
/// [`TextInputValue`]).
///
/// A number column asks for a number, and checks for one: an integer column for a whole one. The
/// browser sends its value as a JSON number, or as text past what a JavaScript number holds exactly,
/// and an empty input as `null`. Its bounds and step are written in the column's own number type:
/// `.min_value(0)` on an `i32` column, `.min_value(0.0)` on an `f64` one.
///
/// A `Decimal` column asks for text that reads as a number, which the browser sends as it was typed,
/// so that no float rounds its digits. Its bounds and step are written as `f64`, such as
/// `.min_value(0.01)`. An IP address column requires an address of its own kind: an `IpAddr` either,
/// an `Ipv4Addr` or `Ipv6Addr` that one.
///
/// A `PasswordHash` column is masked, and its input starts blank: the form sends the plaintext, and
/// the column's setter hashes it.
///
/// `S` is whether the input is [`Masked`], which [`password`](Self::password) makes it and which
/// [`revealable`](TextInput::revealable) needs.
pub struct TextInput<M, V, S = Unmasked> {
    spec: TextInputSpec,
    model: Marker<(M, V, S)>,
}

struct TextInputSpec {
    field: Field,
    input_type: Option<TextInputType>,
    masked: bool,
    number: Option<NumberRule>,
    is_revealable: bool,
    autocomplete: Option<Autocomplete>,
    autocapitalize: Option<Autocapitalize>,
    datalist: Vec<String>,
    mask: Option<schema::Mask>,
    is_copyable: bool,
    merge_tags: Vec<(String, Label)>,
    min_value: Option<Number>,
    max_value: Option<Number>,
    step: Option<Number>,
    prefix: Option<Label>,
    suffix: Option<Label>,
    prefix_icon: Option<Icon>,
    suffix_icon: Option<Icon>,
}

impl<M, V, S> std::fmt::Debug for TextInput<M, V, S> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TextInput")
            .field("masked", &self.spec.masked)
            .field("is_revealable", &self.spec.is_revealable)
            .field("datalist", &self.spec.datalist)
            .field("currency", &self.spec.field.field_rules().currency_hint())
            .field("is_copyable", &self.spec.is_copyable)
            .field("prefix", &self.spec.prefix)
            .field("suffix", &self.spec.suffix)
            .finish_non_exhaustive()
    }
}

/// A [`TextInput`] that shows what is typed.
#[derive(Debug)]
pub enum Unmasked {}

/// A [`TextInput`] made a password with [`password`](TextInput::password).
#[derive(Debug)]
pub enum Masked {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NumberRule {
    Decimal,
    Integer,
}

// Filament's pattern.
const TEL: &str = r"^[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\./0-9]*$";
const TEL_PATTERN: &str = r"[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\./0-9]*";

impl<M, V> TextInput<M, V> {
    /// A text input that writes `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        C::Value: TextInputValue + FormValue,
    {
        let mut field = Field::of(&column, <V as TextInputValue>::NULLABLE);
        field.set_json_schema(V::json_schema);
        if V::LOCALE_MAP {
            field.set_locale_map();
            field.set_json_schema(<String as FormValue>::json_schema);
        }
        let mut input = Self::with_field(field);
        input.spec.field.set_trims();
        if !V::NUMBER && !V::DECIMAL {
            input.spec.field.rules_mut().text();
        }
        if V::PASSWORD {
            input.spec.masked = true;
            input.spec.field.set_password();
        }
        // An empty number input sends `null`, which a column that isn't an `Option` can't take.
        if (V::NUMBER || V::DECIMAL) && !<V as TextInputValue>::NULLABLE {
            input.spec.field.set_needs_value();
        }
        if V::NUMBER {
            input.spec.input_type = Some(TextInputType::Number);
            input = if V::INTEGER { input.integer() } else { input.numeric() };
        }
        // A decimal stays text that reads as a number, so that a float never rounds its digits.
        if V::DECIMAL {
            input = input.numeric();
        }
        if let Some(rule) = V::IP {
            input.spec.field.rules_mut().add(RuleKind::Ip, rule);
        }
        input
    }

    fn with_field(field: Field) -> Self {
        Self {
            spec: TextInputSpec {
                field,
                input_type: None,
                masked: false,
                number: None,
                is_revealable: false,
                autocomplete: None,
                autocapitalize: None,
                datalist: Vec::new(),
                mask: None,
                is_copyable: false,
                merge_tags: Vec::new(),
                min_value: None,
                max_value: None,
                step: None,
                prefix: None,
                suffix: None,
                prefix_icon: None,
                suffix_icon: None,
            },
            model: PhantomData,
        }
    }
}

impl<M, V> TextInput<M, V, Unmasked> {
    /// Masks the input, and never fills it with the record's value, though a form without a record
    /// starts it from its [`default`](Self::default), as a public demo's login does. A blank password
    /// isn't written, so leaving it empty on the edit page keeps the current one.
    pub fn password(mut self) -> TextInput<M, V, Masked>
    where
        V: Text,
    {
        self.spec.field.set_password();
        self.spec.masked = true;
        TextInput {
            spec: self.spec,
            model: PhantomData,
        }
    }
}

impl<M, V> TextInput<M, V, Unmasked> {
    /// Adds a button that copies the value to the clipboard, as for a token that the user pastes
    /// elsewhere.
    pub fn copyable(mut self) -> Self {
        self.spec.is_copyable = true;
        self
    }

    /// Adds a menu beside the input that inserts `tags`, as the subject of an email takes them, each
    /// a value of a type whose serde form is its name, with its label, as
    /// `merge_tags(SubscriberTag::options())` gives them. The column holds a tag as the text
    /// `{{ name }}`, which [`fill_merge_tags`](crate::rich_content::fill_merge_tags) fills, and the
    /// form refuses a tag that isn't one of these.
    ///
    /// # Panics
    ///
    /// When a tag doesn't serialize as a string, or the input asks for an [`email`](Self::email).
    #[track_caller]
    pub fn merge_tags<T: Serialize, L: Into<Label>>(mut self, tags: impl IntoIterator<Item = (T, L)>) -> Self
    where
        V: Text,
    {
        self.spec.merge_tags = tags
            .into_iter()
            .map(|(tag, label)| (merge_tag_name(&tag), label.into()))
            .collect();
        let names = self.spec.merge_tags.iter().map(|(name, _)| name.clone()).collect();
        self.spec
            .field
            .rules_mut()
            .replace(RuleKind::MergeTags, Rule::custom(KnownMergeTags(names)));
        self.spec.assert_merge_tags_fit();
        self
    }
}

impl<M, V> TextInput<M, V, Masked> {
    /// Adds a button that shows and hides the typed password.
    pub fn revealable(mut self) -> Self {
        self.spec.is_revealable = true;
        self
    }

    /// Takes the acting user's current password, as a change to their email address needs: the
    /// form checks a filled one against their hash, as their budget of 5 guesses a minute allows,
    /// and the browser offers the saved password.
    pub fn current_password(mut self) -> Self {
        self.spec.field.set_current_password();
        self.spec.autocomplete = Some(Autocomplete::CurrentPassword);
        self
    }
}

/// A mask that [`TextInput::mask`] writes what is typed through, for a column whose values are `V`:
/// [`Money`] for a number column, and [`Pattern`] for a text one.
#[diagnostic::on_unimplemented(
    message = "a text input of a `{V}` column can't be masked with a `{Self}`",
    label = "this mask doesn't fit the column",
    note = "`Money` masks a number column, whose value stays a number, and `Pattern` masks a text column"
)]
pub trait InputMask<V> {
    /// The mask as the schema carries it.
    fn into_mask(self) -> schema::Mask;
}

/// An amount of money with fixed separators, which the input groups as it is typed, such as
/// `1,250,000`, while the form keeps the number that it reads, whatever the page's locale.
/// [`TextInput::money`] reads and groups an amount in the page's formatting locale instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    /// The character between groups of thousands, such as `,`.
    pub thousands: char,
    /// The character before the fraction, such as `.`.
    pub decimal: char,
    /// How many digits the fraction has, such as `2` for cents, or `0` for a currency without them.
    pub precision: u8,
}

impl<V: Numeric> InputMask<V> for Money {
    fn into_mask(self) -> schema::Mask {
        schema::Mask::Money {
            thousands: self.thousands,
            decimal: self.decimal,
            precision: self.precision,
        }
    }
}

/// A fixed shape of text, such as `99-999-aa`, in which `9` stands for a digit, `a` for a letter and
/// `*` for either, and any other character stands for itself, which the input types for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern(String);

impl Pattern {
    /// The pattern `pattern`, as in `Pattern::new("9999 9999")`.
    pub fn new(pattern: impl Into<String>) -> Self {
        Self(pattern.into())
    }
}

impl<V: Text> InputMask<V> for Pattern {
    fn into_mask(self) -> schema::Mask {
        schema::Mask::Pattern(self.0)
    }
}

fn pattern_regex(pattern: &str) -> String {
    let body: String = pattern
        .chars()
        .map(|char| match char {
            '9' => "[0-9]".to_owned(),
            'a' => "[A-Za-z]".to_owned(),
            '*' => "[A-Za-z0-9]".to_owned(),
            char => format!("\\u{{{:x}}}", u32::from(char)),
        })
        .collect();
    format!("^{body}$")
}

impl<M, V, S> TextInput<M, V, S> {
    /// What the browser may fill the input with, such as [`Autocomplete::Username`] for a login or
    /// [`Autocomplete::Off`] for a field that it mustn't fill. A password otherwise asks for a
    /// `new-password`.
    pub fn autocomplete(mut self, token: Autocomplete) -> Self {
        self.spec.autocomplete = Some(token);
        self
    }

    /// Writes what is typed through `mask`: a [`Money`] amount with fixed separators on a number
    /// column, which keeps its number, or a [`Pattern`] on a text column, which the server requires
    /// too. An amount in the page's own separators takes [`money`](Self::money) instead.
    pub fn mask(mut self, mask: impl InputMask<V>) -> Self {
        let mask = mask.into_mask();
        if let schema::Mask::Pattern(pattern) = &mask {
            self.spec.field.rules_mut().regex(&pattern_regex(pattern));
        }
        self.spec.mask = Some(mask);
        self
    }

    /// Offers the browser's suggestions as the user types, from `suggestions`. The user may still type
    /// another value.
    pub fn datalist<T: Into<String>>(mut self, suggestions: impl IntoIterator<Item = T>) -> Self
    where
        V: Text,
    {
        self.spec.datalist.extend(suggestions.into_iter().map(Into::into));
        self
    }

    /// How a touch keyboard capitalizes what is typed, such as [`Autocapitalize::Words`] for a
    /// name.
    pub fn autocapitalize(mut self, autocapitalize: Autocapitalize) -> Self
    where
        V: Text,
    {
        self.spec.autocapitalize = Some(autocapitalize);
        self
    }

    /// Requires an email address, and asks the browser for one.
    ///
    /// # Panics
    ///
    /// When the input has [merge tags](TextInput::merge_tags).
    #[track_caller]
    pub fn email(mut self) -> Self
    where
        V: Text,
    {
        self.spec.input_type = Some(TextInputType::Email);
        self.spec.field.rules_mut().add(RuleKind::Email, Rule::email());
        self.spec.assert_merge_tags_fit();
        self
    }

    /// Requires a number, and shows a keyboard for one. A number column always does, and its input
    /// reads what is typed in the page's formatting locale, with its decimal and grouping
    /// separators, and submits the number; text keeps the number as it was typed.
    pub fn numeric(mut self) -> Self {
        if self.spec.number.is_none() {
            self.spec.number = Some(NumberRule::Decimal);
            self.spec.field.rules_mut().numeric();
        }
        self
    }

    /// Takes an amount of `currency`, an ISO 4217 code such as `"VND"`: the input reads what is
    /// typed in the page's formatting locale, with its decimal and grouping separators, as
    /// "2.500.000" in Vietnamese or "2,500,000" in English, groups it once the input loses focus,
    /// shows the currency's symbol where the locale writes it, and submits the number, which the
    /// server validates as any other. Text that the locale can't read is a field error, never a zero.
    ///
    /// # Panics
    ///
    /// When `currency` isn't three ASCII letters, so that the panel fails to boot.
    #[track_caller]
    pub fn money(mut self, currency: &str) -> Self
    where
        V: Numeric,
    {
        assert!(
            crate::i18n::is_currency(currency),
            "the currency of the `{}` field is an ISO 4217 code, such as \"EUR\", not {currency:?}",
            self.spec.field.name(),
        );
        self.spec.field.rules_mut().set_currency(currency.to_ascii_uppercase());
        self.numeric()
    }

    /// Takes an amount in the currency that `field` holds, as an ISO 4217 code, which the input follows
    /// as the user changes it. The amount itself stays as it is.
    ///
    /// ```ignore
    /// Select::currency(Invoice::currency),
    /// TextInput::new(Invoice::total).money_from(Invoice::currency),
    /// ```
    ///
    /// While the field has no value, the amount is in the currency of [`money`](Self::money), or a
    /// plain number without one. The input of a repeater's or a builder's item takes a field of the
    /// form around it with [`outer_field`](crate::form::outer_field), such as
    /// `outer_field(Invoice::currency)`.
    ///
    /// The panel fails to boot when the form has no such field.
    pub fn money_from<K, P>(mut self, field: P) -> Self
    where
        V: Numeric,
        P: Parent<M, K>,
        P::Column: Text,
    {
        self.spec.field.rules_mut().set_currency_from(field.name());
        self.numeric()
    }

    /// Edits the amount of a column that counts the minor unit of [`money`](Self::money)'s currency,
    /// as one stored in cents: the input shows 1999 as 19.99 in US dollars, as 1,999 in yen and as
    /// 1.999 in Kuwaiti dinars, and submits what is typed as the column counts it, rounded to a whole
    /// unit. Bounds, steps and the default count the minor unit too, and a message says a bound as
    /// the amount: `.min_value(1000)` asks for at least 10.00 USD. The arrows step by one of the
    /// currency, unless [`step`](Self::step) sets another interval.
    ///
    /// The panel fails to boot when the input has no currency. Where [`money_from`](Self::money_from)
    /// takes it from a field, name the one to start with too, and keep a bound of zero alone, since any
    /// other is another amount in each currency.
    pub fn minor_units(mut self) -> Self
    where
        V: Numeric,
    {
        self.spec.field.rules_mut().set_minor_units();
        self
    }

    /// Requires a whole number, and shows a keyboard for one, as an integer column always does. A
    /// number input then steps by 1.
    pub fn integer(mut self) -> Self {
        if self.spec.number != Some(NumberRule::Integer) {
            self.spec.number = Some(NumberRule::Integer);
            self.spec.field.rules_mut().integer();
        }
        self
    }

    /// Requires a phone number, and shows a keyboard for one.
    pub fn tel(mut self) -> Self
    where
        V: Text,
    {
        let rules = self.spec.field.rules_mut();
        rules.input_mode(InputMode::Tel);
        let rule = Rule::regex(TEL).expect("the phone pattern is valid");
        rules.add_with_json_pattern(RuleKind::Regex, rule, TEL_PATTERN);
        self
    }

    /// Requires an `http` or `https` URL, and shows a keyboard for one.
    pub fn url(mut self) -> Self
    where
        V: Text,
    {
        let rules = self.spec.field.rules_mut();
        rules.input_mode(InputMode::Url);
        rules.add(RuleKind::Url, Rule::url(["http", "https"]));
        self
    }

    /// Requires a number of at least `min`.
    pub fn min_value(mut self, min: V::Number) -> Self
    where
        V: Numeric,
    {
        self.spec.min_value = json_number(min);
        let keyword: Value = min.into();
        let rule = Rule::min_value(min);
        self.spec
            .field
            .rules_mut()
            .add_with_keyword(RuleKind::MinValue, rule, "minimum", keyword);
        self
    }

    /// Requires a number of at most `max`.
    pub fn max_value(mut self, max: V::Number) -> Self
    where
        V: Numeric,
    {
        self.spec.max_value = json_number(max);
        let keyword: Value = max.into();
        let rule = Rule::max_value(max);
        self.spec
            .field
            .rules_mut()
            .add_with_keyword(RuleKind::MaxValue, rule, "maximum", keyword);
        self
    }

    /// Requires a multiple of `divisor`, which the input's arrows then step by unless
    /// [`step`](Self::step) sets another interval.
    pub fn multiple_of(mut self, divisor: V::Number) -> Self
    where
        V: Numeric,
    {
        if self.spec.step.is_none() {
            self.spec.step = json_number(divisor);
        }
        let keyword: Value = divisor.into();
        let rule = Rule::multiple_of(divisor);
        self.spec
            .field
            .rules_mut()
            .add_with_keyword(RuleKind::MultipleOf, rule, "multipleOf", keyword);
        self
    }

    /// Requires a number greater than `column`'s field's, as in
    /// `TextInput::new(Product::price).gt(Product::cost)`.
    pub fn gt<C>(mut self, column: C) -> Self
    where
        V: Numeric,
        C: ModelColumn<M>,
        C::Value: Numeric,
    {
        self.spec
            .field
            .rules_mut()
            .add_compared(RuleKind::Gt, column.name(), Rule::gt);
        self
    }

    /// Requires a number greater than or equal to `column`'s field's.
    pub fn gte<C>(mut self, column: C) -> Self
    where
        V: Numeric,
        C: ModelColumn<M>,
        C::Value: Numeric,
    {
        self.spec
            .field
            .rules_mut()
            .add_compared(RuleKind::Gte, column.name(), Rule::gte);
        self
    }

    /// Requires a number less than `column`'s field's.
    pub fn lt<C>(mut self, column: C) -> Self
    where
        V: Numeric,
        C: ModelColumn<M>,
        C::Value: Numeric,
    {
        self.spec
            .field
            .rules_mut()
            .add_compared(RuleKind::Lt, column.name(), Rule::lt);
        self
    }

    /// Requires a number less than or equal to `column`'s field's.
    pub fn lte<C>(mut self, column: C) -> Self
    where
        V: Numeric,
        C: ModelColumn<M>,
        C::Value: Numeric,
    {
        self.spec
            .field
            .rules_mut()
            .add_compared(RuleKind::Lte, column.name(), Rule::lte);
        self
    }

    /// Sets the interval that the input's arrows step by, such as `0.01` for money. Only the browser
    /// checks it: [`multiple_of`](Self::multiple_of) checks it on the server too.
    pub fn step(mut self, step: V::Number) -> Self
    where
        V: Numeric,
    {
        self.spec.step = json_number(step);
        self
    }

    /// Shows text before the input, such as `https://` or a currency sign. It isn't part of the value.
    pub fn prefix(mut self, prefix: impl Into<Label>) -> Self {
        self.spec.prefix = Some(prefix.into());
        self
    }

    /// Shows text after the input, such as a unit. It isn't part of the value.
    pub fn suffix(mut self, suffix: impl Into<Label>) -> Self {
        self.spec.suffix = Some(suffix.into());
        self
    }

    /// Shows an icon before the input, after the [`prefix`](Self::prefix).
    pub fn prefix_icon(mut self, icon: Icon) -> Self {
        self.spec.prefix_icon = Some(icon);
        self
    }

    /// Shows an icon after the input, before the [`suffix`](Self::suffix).
    pub fn suffix_icon(mut self, icon: Icon) -> Self {
        self.spec.suffix_icon = Some(icon);
        self
    }

    /// Sets the value the create page starts with, which a create also writes when the input leaves
    /// the field out: text, or a number in the column's number type. A required column needs one,
    /// unless the field is required on create.
    pub fn default(mut self, value: impl TextInputDefault<V>) -> Self {
        self.spec.field.set_default(value.into_value());
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(async |user: &User| Ok(user.name.clone()))`. A create also writes it
    /// when the input leaves the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens. An error of
    /// `default` answers the page.
    pub fn default_with<U, D>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = D> + Send + Sync + 'static,
    ) -> Self
    where
        U: Send + Sync + 'static,
        D: TextInputDefault<V>,
    {
        self.spec
            .field
            .set_default_with(default, |value| Some(value.into_value()));
        self
    }
}

impl TextInputSpec {
    #[track_caller]
    fn assert_merge_tags_fit(&self) {
        assert!(
            self.merge_tags.is_empty() || self.input_type != Some(TextInputType::Email),
            "the `{}` field takes an email address, which no merge tag is: drop `email` or `merge_tags`",
            self.field.name(),
        );
    }

    fn to_builtin(&self) -> schema::TextInput {
        let rules = self.field.field_rules();
        schema::TextInput {
            field: self.field.base(),
            // A masked input stays a password whatever else it asks for, so that the record's value
            // never fills it.
            input_type: if self.masked {
                Some(TextInputType::Password)
            } else {
                self.input_type
            },
            revealable: self.is_revealable,
            autocomplete: self.autocomplete,
            autocapitalize: self.autocapitalize,
            datalist: self.datalist.clone(),
            mask: self.mask.clone(),
            currency: rules.currency_hint().map(str::to_owned),
            currency_from: rules.currency_from().map(str::to_owned),
            minor_units: rules.is_in_minor_units(),
            copyable: self.is_copyable,
            merge_tags: merge_tags_schema(&self.merge_tags),
            nullable: self.field.is_nullable(),
            max_length: rules.max_length_hint(),
            min_length: rules.min_length_hint(),
            pattern: rules.pattern_hint(),
            input_mode: rules.input_mode_hint(),
            min_value: self.min_value.clone(),
            max_value: self.max_value.clone(),
            step: self.step.clone(),
            prefix: self.prefix.as_ref().map(Label::text),
            suffix: self.suffix.as_ref().map(Label::text),
            prefix_icon: self.prefix_icon,
            suffix_icon: self.suffix_icon,
        }
    }
}

field!(TextInput<V, S>, TextInputSpec);
derived!(TextInput<V, S>);
trimmed!(TextInput<V, S>);
super::affix_actions!(TextInput<V, S>);
text_rules!(TextInput<V, S> where V: Text);

/// A value that [`TextInput::default`] takes for a column of type `V`: text for a text column, and
/// the column's number type for a number column.
#[diagnostic::on_unimplemented(
    message = "a text input of a `{V}` column can't start with a `{Self}`",
    label = "this isn't a value of the column",
    note = "a text column starts with text, and a number column with a number of its own type, such as `5` for an `i32` column or `0.5` for an `f64` one"
)]
pub trait TextInputDefault<V> {
    /// The default as JSON.
    fn into_value(self) -> Value;
}

impl<T: Into<String>> TextInputDefault<String> for T {
    fn into_value(self) -> Value {
        Value::String(self.into())
    }
}

impl<T: Into<String>> TextInputDefault<Option<String>> for T {
    fn into_value(self) -> Value {
        Value::String(self.into())
    }
}

macro_rules! value_defaults {
    ($($ty:ty),*) => {
        $(
            impl TextInputDefault<$ty> for $ty {
                fn into_value(self) -> Value {
                    <$ty as FormValue>::encode(self)
                }
            }

            impl TextInputDefault<Option<$ty>> for $ty {
                fn into_value(self) -> Value {
                    <$ty as FormValue>::encode(self)
                }
            }
        )*
    };
}

value_defaults!(
    i8, i16, i32, i64, u8, u16, u32, u64, usize, f32, f64, Decimal, IpAddr, Ipv4Addr, Ipv6Addr
);

// A NaN or infinite float has no JSON number, so it gives no hint.
fn json_number(value: impl Into<Value>) -> Option<Number> {
    match value.into() {
        Value::Number(number) => Some(number),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use serde_json::json;

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation};
    use crate::model_column::fixtures::Post;

    fn schema<V: 'static, S: 'static>(input: TextInput<Post, V, S>) -> Value {
        serde_json::to_value(input.spec.to_schema()).unwrap()
    }

    fn rules<V, S>(input: TextInput<Post, V, S>) -> Vec<String> {
        input
            .spec
            .field
            .rules()
            .iter()
            .map(|rule| format!("{rule:?}"))
            .collect()
    }

    fn accepts(form: &Form<Post>, name: &str, value: Value) -> bool {
        let Value::Object(input) = json!({ name: value }) else {
            unreachable!()
        };
        let mut future = pin!(form.spec.validate(Operation::Edit, input, None, |_| Rule::required()));
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(result) => result.is_ok(),
            Poll::Pending => unreachable!("validation without database rules never waits"),
        }
    }

    #[test]
    fn variants_set_the_input_type_or_keyboard() {
        assert_eq!(schema(TextInput::new(Post::TITLE).email())["type"], json!("email"));
        assert_eq!(
            schema(TextInput::new(Post::TITLE).password())["type"],
            json!("password")
        );
        let tel = schema(TextInput::new(Post::TITLE).tel());
        assert_eq!((tel.get("type"), &tel["inputMode"]), (None, &json!("tel")));
        let url = schema(TextInput::new(Post::BODY).url());
        assert_eq!((url.get("type"), &url["inputMode"]), (None, &json!("url")));
    }

    #[test]
    fn variants_validate_what_they_ask_for() {
        let debug = |rule: Rule| format!("{rule:?}");
        assert_eq!(rules(TextInput::new(Post::TITLE).email()), [debug(Rule::email())]);
        assert_eq!(
            rules(TextInput::new(Post::TITLE).url()),
            [debug(Rule::url(["http", "https"]))]
        );
        assert_eq!(
            rules(TextInput::new(Post::TITLE).tel()),
            [debug(Rule::regex(TEL).unwrap())]
        );
        assert!(rules(TextInput::new(Post::SECRET).password()).is_empty());
        assert_eq!(rules(TextInput::new(Post::TITLE).numeric().numeric()).len(), 1);
    }

    #[test]
    fn a_number_that_isnt_an_option_is_required_unless_the_form_gives_it_a_default() {
        let views = TextInput::new(Post::VIEWS);
        assert!(views.spec.field.is_required() && schema(views)["required"] == json!(true));
        assert!(
            !TextInput::new(Post::RATING)
                .spec
                .field
                .is_required_on(Operation::Create)
        );
        assert!(
            !TextInput::new(Post::VIEWS)
                .default(0)
                .spec
                .field
                .is_required_on(Operation::Create)
        );
        let locked = TextInput::new(Post::VIEWS).disabled_on(Operation::Edit);
        assert!(
            locked.spec.field.is_required_on(Operation::Create) && !locked.spec.field.is_required_on(Operation::Edit)
        );
        assert!(!accepts(
            &Form::new().components((TextInput::new(Post::VIEWS),)),
            "views",
            Value::Null
        ));
    }

    #[test]
    fn length_limits_are_hinted_to_the_browser() {
        let title = schema(TextInput::new(Post::TITLE).max_length(255).min_length(3));
        assert_eq!((&title["maxLength"], &title["minLength"]), (&json!(255), &json!(3)));
        assert_eq!(title.get("nullable"), None);
        assert_eq!(schema(TextInput::new(Post::BODY))["nullable"], json!(true));
    }

    #[test]
    fn affixes_are_shown_around_the_input() {
        let url = schema(TextInput::new(Post::TITLE).url().prefix("https://").suffix(".com"));
        assert_eq!((&url["prefix"], &url["suffix"]), (&json!("https://"), &json!(".com")));
        let plain = schema(TextInput::new(Post::TITLE));
        assert_eq!((plain.get("prefix"), plain.get("suffix")), (None, None));
        assert!(rules(TextInput::new(Post::TITLE).prefix("$")).is_empty());
    }

    #[test]
    fn merge_tags_are_offered_and_any_other_is_refused() {
        let input = || {
            TextInput::new(Post::TITLE)
                .merge_tags([("old", "Old")])
                .merge_tags([("first_name", "First name")])
        };
        assert_eq!(
            schema(input())["mergeTags"],
            json!([{ "name": "first_name", "label": "First name" }])
        );
        assert_eq!(schema(TextInput::new(Post::TITLE)).get("mergeTags"), None);
        let form = Form::new().components((input(),));
        for (title, taken) in [
            ("Hi {{ first_name }}, {{first_name}}", true),
            ("Braces {{ }} and { old }", true),
            ("Hi {{ old }}", false),
            ("Hi {{ first_name }}, {{ nickname }}", false),
        ] {
            assert_eq!(accepts(&form, "title", json!(title)), taken, "{title}");
        }
    }

    #[test]
    #[should_panic(expected = "the `title` field takes an email address, which no merge tag is")]
    fn an_email_address_takes_no_merge_tags() {
        let _ = TextInput::new(Post::TITLE)
            .merge_tags([("first_name", "First name")])
            .email();
    }

    #[test]
    fn a_password_hash_is_masked_and_can_be_revealed() {
        let secret = schema(TextInput::new(Post::SECRET));
        assert_eq!((&secret["type"], secret.get("revealable")), (&json!("password"), None));
        assert_eq!(schema(TextInput::new(Post::SECRET).email())["type"], json!("password"));
        let revealable = schema(TextInput::new(Post::SECRET).password().revealable().min_length(8));
        assert_eq!(
            (&revealable["type"], &revealable["revealable"], &revealable["minLength"]),
            (&json!("password"), &json!(true), &json!(8))
        );

        // Like a password on any text column, a blank one isn't written.
        let form = Form::<Post>::new().components((TextInput::new(Post::SECRET),));
        let input = |value: Value| [("secret".to_owned(), value)].into_iter().collect();
        assert!(
            form.spec
                .dehydrate(Operation::Edit, input(json!(" ")), None)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            form.spec
                .dehydrate(Operation::Edit, input(json!("hunter22")), None)
                .unwrap()["secret"],
            json!("hunter22")
        );
    }

    #[test]
    fn a_number_column_asks_for_a_number_of_its_type() {
        let views = schema(TextInput::new(Post::VIEWS));
        assert_eq!(
            views,
            json!({
                "component": "TextInput",
                "name": "views",
                "label": "Views",
                "required": true,
                "type": "number",
                "inputMode": "numeric",
            })
        );
        let rating = schema(TextInput::new(Post::RATING));
        assert_eq!(
            (&rating["type"], &rating["inputMode"], &rating["nullable"]),
            (&json!("number"), &json!("decimal"), &json!(true))
        );
        assert_eq!(
            schema(TextInput::new(Post::RATING).integer())["inputMode"],
            json!("numeric")
        );
        assert_eq!(
            rules(TextInput::new(Post::VIEWS).default(0).numeric().integer()).len(),
            1
        );
    }

    #[test]
    fn bounds_steps_and_defaults_are_written_in_the_columns_number_type() {
        let views = schema(
            TextInput::new(Post::VIEWS)
                .numeric()
                .min_value(0)
                .max_value(1_000)
                .step(10)
                .default(5),
        );
        assert_eq!(
            (
                &views["minValue"],
                &views["maxValue"],
                &views["step"],
                &views["default"]
            ),
            (&json!(0), &json!(1_000), &json!(10), &json!(5))
        );
        let rating = schema(
            TextInput::new(Post::RATING)
                .min_value(0.5)
                .max_value(f64::NAN)
                .step(0.5),
        );
        assert_eq!((&rating["minValue"], &rating["step"]), (&json!(0.5), &json!(0.5)));
        assert!(rating.get("maxValue").is_none());
        assert_eq!(
            schema(TextInput::new(Post::BODY).default("Hello"))["default"],
            json!("Hello")
        );
    }

    #[test]
    fn the_server_checks_the_type_and_the_bounds() {
        let form = Form::<Post>::new().components((TextInput::new(Post::VIEWS).min_value(1).max_value(10),));
        for (value, valid) in [
            (json!(1), true),
            (json!("10"), true),
            (json!(0), false),
            (json!(11), false),
            (json!(2.5), false),
            (json!("many"), false),
        ] {
            assert_eq!(accepts(&form, "views", value.clone()), valid, "views {value}");
        }
        let form = Form::<Post>::new().components((TextInput::new(Post::RATING).max_value(5.0),));
        for (value, valid) in [
            (json!(4.5), true),
            (json!(null), true),
            (json!(5.5), false),
            (json!("NaN"), false),
        ] {
            assert_eq!(accepts(&form, "rating", value.clone()), valid, "rating {value}");
        }

        let whole = Form::<Post>::new().components((TextInput::new(Post::RATING).integer(),));
        assert!(accepts(&whole, "rating", json!(4)));
        assert!(!accepts(&whole, "rating", json!(4.5)));
    }

    #[test]
    fn an_unsigned_column_takes_a_whole_number_as_a_number_or_as_text() {
        let shares = TextInput::new(Post::SHARES).default(u64::MAX);
        assert_eq!(schema(shares)["default"], json!("18446744073709551615"));
        let form = Form::<Post>::new().components((TextInput::new(Post::SHARES),));
        for (value, valid) in [
            (json!(3), true),
            (json!(u64::MAX), true),
            (json!("18446744073709551615"), true),
            (json!("1.5"), false),
        ] {
            assert_eq!(accepts(&form, "shares", value.clone()), valid, "shares {value}");
        }
    }

    #[test]
    fn a_decimal_column_keeps_the_digits_as_typed() {
        let price = TextInput::new(Post::PRICE)
            .min_value(0.01)
            .default("19.99".parse::<Decimal>().unwrap());
        let price = schema(price);
        assert_eq!(price.get("type"), None);
        assert_eq!(
            (&price["inputMode"], &price["minValue"], &price["default"]),
            (&json!("decimal"), &json!(0.01), &json!("19.99"))
        );
        let form = Form::<Post>::new().components((TextInput::new(Post::PRICE).min_value(0.01),));
        for (value, valid) in [
            (json!("19.99"), true),
            (json!("0.0100000000000000000001"), true),
            (json!(19.99), true),
            (json!("0.001"), false),
            (json!("19,99"), false),
            (json!(null), false),
        ] {
            assert_eq!(accepts(&form, "price", value.clone()), valid, "price {value}");
        }
    }

    #[test]
    fn an_ip_address_column_requires_an_address() {
        let form = Form::<Post>::new().components((TextInput::new(Post::IP_ADDRESS),));
        for (value, valid) in [
            (json!("192.0.2.1"), true),
            (json!("2001:db8::1"), true),
            (json!(null), true),
            (json!("192.0.2.256"), false),
            (json!("localhost"), false),
        ] {
            assert_eq!(accepts(&form, "ip_address", value.clone()), valid, "ip_address {value}");
        }
    }

    #[test]
    fn a_money_mask_keeps_the_number_that_the_column_reads() {
        let money = Money {
            thousands: ',',
            decimal: '.',
            precision: 0,
        };
        let views = schema(TextInput::new(Post::VIEWS).mask(money));
        assert_eq!(
            views["mask"],
            json!({ "money": { "thousands": ",", "decimal": ".", "precision": 0 } })
        );
        assert_eq!(views["type"], json!("number"));
        let form = Form::<Post>::new().components((TextInput::new(Post::VIEWS).mask(money),));
        assert!(accepts(&form, "views", json!(1_250_000)));
        assert!(!accepts(&form, "views", json!("1,250,000")));
    }

    #[test]
    fn money_keeps_the_number_that_the_column_reads() {
        let views = schema(TextInput::new(Post::VIEWS).money("vnd"));
        assert_eq!((&views["currency"], &views["type"]), (&json!("VND"), &json!("number")));
        let form = Form::<Post>::new().components((TextInput::new(Post::VIEWS).money("VND"),));
        assert!(accepts(&form, "views", json!(1_250_000)));
        assert!(!accepts(&form, "views", json!("1.250.000")));
    }

    #[test]
    #[should_panic(expected = "the currency of the `views` field is an ISO 4217 code")]
    fn moneys_currency_is_an_iso_code() {
        let _ = TextInput::new(Post::VIEWS).money("dong");
    }

    #[test]
    fn an_amount_in_minor_units_keeps_what_the_column_counts() {
        let views = || TextInput::new(Post::VIEWS).minor_units().money("USD").min_value(1000);
        let schema = schema(views());
        assert_eq!(
            (&schema["minorUnits"], &schema["minValue"], &schema["type"]),
            (&json!(true), &json!(1000), &json!("number"))
        );
        let form = Form::<Post>::new().components((views(),));
        assert!(accepts(&form, "views", json!(1999)));
        assert!(!accepts(&form, "views", json!(999)));
        assert!(!accepts(&form, "views", json!(19.99)));
    }

    #[test]
    fn a_pattern_mask_requires_its_shape() {
        let code = TextInput::new(Post::TITLE).mask(Pattern::new("99-aa*.9"));
        let pattern = schema(TextInput::new(Post::TITLE).mask(Pattern::new("99-aa*.9")));
        assert_eq!(pattern["mask"], json!({ "pattern": "99-aa*.9" }));
        assert_eq!(
            pattern["pattern"],
            json!(r"^[0-9][0-9]\u{2d}[A-Za-z][A-Za-z][A-Za-z0-9]\u{2e}[0-9]$")
        );
        let form = Form::<Post>::new().components((code,));
        for (value, valid) in [
            ("12-ab3.4", true),
            ("12-abc.4", true),
            ("12-ab3x4", false),
            ("1-ab3.4", false),
        ] {
            assert_eq!(accepts(&form, "title", json!(value)), valid, "{value}");
        }
    }

    #[test]
    fn text_details_reach_the_browser() {
        let city = schema(
            TextInput::new(Post::TITLE)
                .datalist(["Hà Nội", "Đà Nẵng"])
                .autocapitalize(Autocapitalize::Words)
                .autocomplete(Autocomplete::AddressLevel2)
                .copyable(),
        );
        assert_eq!(
            (
                &city["datalist"],
                &city["autocapitalize"],
                &city["autocomplete"],
                &city["copyable"]
            ),
            (
                &json!(["Hà Nội", "Đà Nẵng"]),
                &json!("words"),
                &json!("address-level2"),
                &json!(true)
            )
        );
        let plain = schema(TextInput::new(Post::TITLE));
        for absent in ["datalist", "autocapitalize", "autocomplete", "copyable", "mask"] {
            assert!(plain.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn a_current_password_asks_the_browser_for_the_saved_one() {
        let current = TextInput::new(Post::TITLE).password().current_password();
        assert!(current.spec.field.is_current_password());
        let schema = schema(current);
        assert_eq!(
            (&schema["type"], &schema["autocomplete"]),
            (&json!("password"), &json!("current-password"))
        );
        assert!(!TextInput::new(Post::TITLE).password().spec.field.is_current_password());
    }
}
