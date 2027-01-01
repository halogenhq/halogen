use serde::{Deserialize, Serialize};
use serde_json::Number;

use super::{FieldBase, MergeTag, is_false};
use crate::Icon;

/// A single-line input of text or a number. A number input's value is a JSON number, or `null` for
/// an empty input.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextInput {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The input's `type`. It defaults to `text`.
    #[serde(rename = "type")]
    pub input_type: Option<TextInputType>,
    /// Whether a button shows and hides a password as typed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub revealable: bool,
    /// What the browser may fill the input with, an `autocomplete` token such as `username` or
    /// `current-password`. A password defaults to `new-password`.
    pub autocomplete: Option<Autocomplete>,
    /// How a phone's keyboard capitalizes what is typed.
    pub autocapitalize: Option<Autocapitalize>,
    /// Values that the browser suggests as the user types, from which they may still differ.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub datalist: Vec<String>,
    /// The mask that the input shows its value through, which the value itself doesn't hold.
    pub mask: Option<Mask>,
    /// The ISO 4217 code of the currency of a money input, as in `"VND"`. The input reads and
    /// groups the amount in the page's formatting locale, with the currency's decimal places, shows
    /// the currency's symbol where the locale writes it, and keeps a JSON number.
    pub currency: Option<String>,
    /// The name of the field whose value is the currency of the amount, an ISO 4217 code. An item's
    /// input names a field of the form around it with a `../` for each form out, as a condition does.
    /// The input follows the field as the user changes it, and takes `currency` while the field has
    /// no value. The amount itself stays as it is.
    pub currency_from: Option<String>,
    /// Whether the value counts the minor unit of its `currency`, as an amount stored in cents. The
    /// input shows and reads the amount itself, with the digits that ISO 4217 gives that currency, so
    /// `1999` is 19.99 for `USD`, 1,999 for `JPY` and 1.999 for `KWD`, and rounds what is typed to a
    /// whole minor unit. `min_value`, `max_value`, `step` and the default count the minor unit too.
    /// Without a `step`, the arrows step by one of the currency.
    #[serde(default, skip_serializing_if = "is_false")]
    pub minor_units: bool,
    /// Whether a button beside the input copies its value to the clipboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub copyable: bool,
    /// Whether the column takes `null`, which the renderer sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The most characters the value may have.
    pub max_length: Option<usize>,
    /// The fewest characters the value may have.
    pub min_length: Option<usize>,
    /// The merge tags that a menu beside the input inserts at the caret. The value holds a tag as the
    /// text `{{ name }}`, which the application fills, and a value with a tag that isn't listed is
    /// invalid.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merge_tags: Vec<MergeTag>,
    /// A regex that the whole value must match, as the input's `pattern` checks it.
    pub pattern: Option<String>,
    /// The keyboard that the browser shows. A number input whose mode is `numeric` steps by 1.
    pub input_mode: Option<InputMode>,
    /// The smallest number a number input takes.
    pub min_value: Option<Number>,
    /// The largest number a number input takes.
    pub max_value: Option<Number>,
    /// The interval a number input's arrows step by. Without it, an integer steps by 1 and a decimal
    /// takes any value.
    pub step: Option<Number>,
    /// Text shown before the input, such as a URL's start.
    pub prefix: Option<String>,
    /// Text shown after the input, such as a unit.
    pub suffix: Option<String>,
    /// An icon shown before the input, after the prefix.
    pub prefix_icon: Option<Icon>,
    /// An icon shown after the input, before the suffix.
    pub suffix_icon: Option<Icon>,
}

builtin!(TextInput);

/// A text input's `type`, when it isn't `text`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextInputType {
    /// An email address, which the browser checks and offers a keyboard for.
    Email,
    /// A number, which the form submits as a JSON number.
    Number,
    /// A password, whose characters the input hides.
    Password,
}

/// The mask that a text input shows its value through. The value that the form holds and sends is
/// the unmasked one, which the server validates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mask {
    /// A fixed shape: `9` takes a digit, `a` a letter and `*` either, and any other character is
    /// shown where it stands, as the spaces of `9999 9999`. The value holds only what was typed in
    /// the slots, and must fill every one.
    Pattern(String),
    /// A sum of money in a number column, with fixed separators whatever the page's locale: the
    /// input groups the digits by three with `thousands` and shows up to `precision` digits after
    /// `decimal`, while the value stays a JSON number. An input's `currency` reads the locale's.
    #[serde(rename_all = "camelCase")]
    Money {
        /// The character between groups of three digits, such as `,`.
        thousands: char,
        /// The character before the decimals, such as `.`.
        decimal: char,
        /// How many digits may follow the decimal character. A whole sum has none.
        precision: u8,
    },
}

/// A token of the HTML `autocomplete` attribute, which tells the browser what it may fill an input
/// with (WHATWG HTML, Autofill).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[allow(missing_docs)]
pub enum Autocomplete {
    Off,
    On,
    Name,
    HonorificPrefix,
    GivenName,
    AdditionalName,
    FamilyName,
    HonorificSuffix,
    Nickname,
    Email,
    Username,
    NewPassword,
    CurrentPassword,
    OneTimeCode,
    OrganizationTitle,
    Organization,
    StreetAddress,
    AddressLine1,
    AddressLine2,
    AddressLine3,
    AddressLevel4,
    AddressLevel3,
    AddressLevel2,
    AddressLevel1,
    Country,
    CountryName,
    PostalCode,
    CcName,
    CcNumber,
    CcExp,
    CcCsc,
    TransactionCurrency,
    TransactionAmount,
    Language,
    Bday,
    Sex,
    Tel,
    TelNational,
    Url,
    Photo,
}

/// How a phone's keyboard capitalizes what is typed, the HTML `autocapitalize` attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Autocapitalize {
    /// Nothing is capitalized, as for a code or a handle.
    None,
    /// The first letter of each sentence.
    Sentences,
    /// The first letter of each word, as for a name or a city.
    Words,
    /// Every letter, as for a code of capitals.
    Characters,
}

/// A text input's `inputMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InputMode {
    /// Digits and a decimal separator.
    Decimal,
    /// Digits only.
    Numeric,
    /// A telephone keypad.
    Tel,
    /// A keyboard for URLs.
    Url,
}
