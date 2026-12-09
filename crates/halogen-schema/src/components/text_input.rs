use serde::{Deserialize, Serialize};
use serde_json::Number;

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};
use crate::Icon;

/// A single-line input of text or a number. A number input's value is a JSON number, or `null` for
/// an empty input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextInput {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The input's `type`. It defaults to `text`.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub input_type: Option<TextInputType>,
    /// Whether a button shows and hides a password as typed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub revealable: bool,
    /// What the browser may fill the input with, an `autocomplete` token such as `username` or
    /// `current-password`. A password defaults to `new-password`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autocomplete: Option<Autocomplete>,
    /// How a phone's keyboard capitalizes what is typed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autocapitalize: Option<Autocapitalize>,
    /// Values that the browser suggests as the user types, from which they may still differ.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub datalist: Vec<String>,
    /// The mask that the input shows its value through, which the value itself doesn't hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<Mask>,
    /// The ISO 4217 code of the currency of a money input, as in `"VND"`. The input reads and
    /// groups the amount in the page's formatting locale, with the currency's decimal places, shows
    /// the currency's symbol where the locale writes it, and keeps a JSON number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Whether a button beside the input copies its value to the clipboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub copyable: bool,
    /// Whether the column takes `null`, which the renderer sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The most characters the value may have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    /// The fewest characters the value may have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,
    /// A regex that the whole value must match, as the input's `pattern` checks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// The keyboard that the browser shows. A number input whose mode is `numeric` steps by 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_mode: Option<InputMode>,
    /// The smallest number a number input takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "number"))]
    pub min_value: Option<Number>,
    /// The largest number a number input takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "number"))]
    pub max_value: Option<Number>,
    /// The interval a number input's arrows step by. Without it, an integer steps by 1 and a decimal
    /// takes any value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "number"))]
    pub step: Option<Number>,
    /// Text shown before the input, such as a URL's start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Text shown after the input, such as a unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    /// An icon shown before the input, after the prefix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix_icon: Option<Icon>,
    /// An icon shown after the input, before the suffix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix_icon: Option<Icon>,
}

builtin!(TextInput);

/// A text input's `type`, when it isn't `text`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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
#[cfg_attr(test, derive(TS))]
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
#[cfg_attr(test, derive(TS))]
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
#[cfg_attr(test, derive(TS))]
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
#[cfg_attr(test, derive(TS))]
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, ColumnSpan, Component, Operation, Responsive};

    #[test]
    fn round_trips_and_converts_into_an_open_component() {
        let password = BuiltinComponent::TextInput(TextInput {
            field: FieldBase {
                required: true,
                hidden_on: vec![Operation::Edit],
                column_span: Responsive::all(ColumnSpan::Full),
                ..field("password")
            },
            input_type: Some(TextInputType::Password),
            revealable: true,
            max_length: Some(72),
            ..TextInput::default()
        });
        let expected = json!({
            "component": "TextInput",
            "name": "password",
            "label": "Label",
            "required": true,
            "hiddenOn": ["edit"],
            "columnSpan": { "default": "full" },
            "type": "password",
            "revealable": true,
            "maxLength": 72,
        });
        assert_eq!(round_trip(password.clone()), expected);
        assert_eq!(serde_json::to_value(Component::from(password)).unwrap(), expected);
        let price = round_trip(BuiltinComponent::TextInput(TextInput {
            field: field("price"),
            prefix: Some("$".into()),
            suffix: Some("USD".into()),
            prefix_icon: Some(Icon::Banknote),
            ..TextInput::default()
        }));
        assert_eq!((&price["prefix"], &price["suffix"]), (&json!("$"), &json!("USD")));
        assert_eq!(price["prefixIcon"], json!("banknote"));
    }

    #[test]
    fn money_masks_autofill_and_suggestions_round_trip() {
        let fee = round_trip(BuiltinComponent::TextInput(TextInput {
            field: field("fee"),
            input_type: Some(TextInputType::Number),
            mask: Some(Mask::Money {
                thousands: ',',
                decimal: '.',
                precision: 0,
            }),
            copyable: true,
            ..TextInput::default()
        }));
        assert_eq!(
            (&fee["mask"], &fee["copyable"]),
            (
                &json!({ "money": { "thousands": ",", "decimal": ".", "precision": 0 } }),
                &json!(true)
            )
        );
        let price = round_trip(BuiltinComponent::TextInput(TextInput {
            field: field("price"),
            input_type: Some(TextInputType::Number),
            currency: Some("VND".into()),
            ..TextInput::default()
        }));
        assert_eq!(price["currency"], json!("VND"));
        let city = round_trip(BuiltinComponent::TextInput(TextInput {
            field: field("city"),
            autocomplete: Some(Autocomplete::AddressLevel2),
            autocapitalize: Some(Autocapitalize::Words),
            datalist: vec!["Hanoi".into()],
            mask: Some(Mask::Pattern("99-99".into())),
            ..TextInput::default()
        }));
        assert_eq!(
            (
                &city["autocomplete"],
                &city["autocapitalize"],
                &city["datalist"],
                &city["mask"]
            ),
            (
                &json!("address-level2"),
                &json!("words"),
                &json!(["Hanoi"]),
                &json!({ "pattern": "99-99" })
            )
        );
    }

    #[test]
    fn a_number_input_carries_its_bounds_as_numbers() {
        let rating = round_trip(BuiltinComponent::TextInput(TextInput {
            field: field("rating"),
            input_type: Some(TextInputType::Number),
            nullable: true,
            input_mode: Some(InputMode::Decimal),
            min_value: Some(0.into()),
            max_value: Number::from_f64(5.5),
            step: Number::from_f64(0.5),
            ..TextInput::default()
        }));
        assert_eq!(
            rating,
            json!({
                "component": "TextInput",
                "name": "rating",
                "label": "Label",
                "required": false,
                "type": "number",
                "nullable": true,
                "inputMode": "decimal",
                "minValue": 0,
                "maxValue": 5.5,
                "step": 0.5,
            })
        );
    }
}
