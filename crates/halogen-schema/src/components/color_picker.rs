use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A color input. The wire carries the color as hex text, such as `#f59e0b`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ColorPicker {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which an empty input then sends.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
}

builtin!(ColorPicker);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let color = round_trip(BuiltinComponent::ColorPicker(ColorPicker {
            field: field("color"),
            nullable: true,
        }));
        assert_eq!(color["component"], json!("ColorPicker"));
        assert_eq!(color["nullable"], json!(true));
    }
}
