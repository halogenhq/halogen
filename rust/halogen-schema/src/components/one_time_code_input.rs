use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A one-time code of digits, one box per digit, which takes a pasted or autofilled code whole: a
/// sign-in code from an authenticator app or an email.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct OneTimeCodeInput {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// How many digits the code has, one box each.
    pub length: u8,
    /// Whether the form submits once every digit is in, as a sign-in challenge does.
    #[serde(default, skip_serializing_if = "is_false")]
    pub submit_on_completion: bool,
}

builtin!(OneTimeCodeInput);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let code = round_trip(BuiltinComponent::OneTimeCodeInput(OneTimeCodeInput {
            field: field("code"),
            nullable: false,
            length: 6,
            submit_on_completion: true,
        }));
        assert_eq!(code["component"], json!("OneTimeCodeInput"));
        assert_eq!(
            (&code["length"], &code["submitOnCompletion"]),
            (&json!(6), &json!(true))
        );
        assert_eq!(code.get("nullable"), None);
    }
}
