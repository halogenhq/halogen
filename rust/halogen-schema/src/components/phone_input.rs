use serde::{Deserialize, Serialize};

use super::{Autocomplete, FieldBase, is_false};

/// A phone number input. The wire carries the number in E.164, as in `+842438260199`, and the text as
/// typed where it isn't a number, which the server refuses.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneInput {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which an empty input then sends.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The ISO 3166-1 alpha-2 code of the country that a number without a calling code belongs to.
    pub default_country: Option<String>,
    /// The ISO 3166-1 alpha-2 codes of the countries whose numbers the input takes, in the order that it
    /// offers them. Empty for any country's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub countries: Vec<String>,
    /// How the input shows a number. It defaults to [`PhoneFormat::International`].
    pub format: Option<PhoneFormat>,
    /// What the browser may fill the input with. It defaults to [`Autocomplete::Tel`].
    pub autocomplete: Option<Autocomplete>,
}

builtin!(PhoneInput);

/// How a phone number is written. The value itself stays in E.164.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PhoneFormat {
    /// With the country's calling code, as in `+84 24 3826 0199`.
    International,
    /// As its own country dials it, as in `024 3826 0199`.
    National,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let any = round_trip(BuiltinComponent::PhoneInput(PhoneInput {
            field: field("phone"),
            ..PhoneInput::default()
        }));
        assert_eq!(any["component"], json!("PhoneInput"));
        for absent in ["nullable", "defaultCountry", "countries", "format", "autocomplete"] {
            assert!(any.get(absent).is_none(), "{absent}");
        }

        let local = round_trip(BuiltinComponent::PhoneInput(PhoneInput {
            field: field("phone"),
            nullable: true,
            default_country: Some("VN".into()),
            countries: vec!["VN".into(), "SG".into()],
            format: Some(PhoneFormat::National),
            autocomplete: Some(Autocomplete::Off),
        }));
        assert_eq!(
            [
                &local["nullable"],
                &local["defaultCountry"],
                &local["countries"],
                &local["format"],
                &local["autocomplete"]
            ],
            [
                &json!(true),
                &json!("VN"),
                &json!(["VN", "SG"]),
                &json!("national"),
                &json!("off")
            ]
        );
    }
}
