use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};

/// A one-time code of digits, one box per digit, which takes a pasted or autofilled code whole: a
/// sign-in code from an authenticator app or an email.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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
