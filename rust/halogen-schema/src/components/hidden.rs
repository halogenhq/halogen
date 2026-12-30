use serde::{Deserialize, Serialize};

use super::FieldBase;

/// A field that shows nothing and writes its value: the record's own on the edit page, or its
/// `default` on the create page. The value is client-controlled: the browser sends it like any
/// other input, so the server must not trust it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hidden {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
}

builtin!(Hidden);
