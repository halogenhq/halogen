use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::FieldBase;

/// A field that shows nothing and writes its value: the record's own on the edit page, or its
/// `default` on the create page. The value is client-controlled: the browser sends it like any
/// other input, so the server must not trust it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Hidden {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
}

builtin!(Hidden);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let source = round_trip(BuiltinComponent::Hidden(Hidden {
            field: FieldBase {
                default: Some(json!("admin")),
                ..field("source")
            },
        }));
        assert_eq!(source["component"], json!("Hidden"));
        assert_eq!(source["name"], json!("source"));
        assert_eq!(source["default"], json!("admin"));
    }
}
