use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};

/// A checkbox with its label beside it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Checkbox {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the box must be checked, as Laravel's `accepted` rule checks, such as for terms.
    #[serde(default, skip_serializing_if = "is_false")]
    pub accepted: bool,
}

builtin!(Checkbox);
