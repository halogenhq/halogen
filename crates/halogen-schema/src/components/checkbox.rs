use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A checkbox with its label beside it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let featured = round_trip(BuiltinComponent::Checkbox(Checkbox {
            field: FieldBase {
                default: Some(json!(false)),
                ..field("featured")
            },
            accepted: false,
        }));
        assert_eq!(featured["component"], json!("Checkbox"));
        assert_eq!(featured["default"], json!(false));
        assert!(featured.get("accepted").is_none());

        let terms = round_trip(BuiltinComponent::Checkbox(Checkbox {
            accepted: true,
            ..Checkbox::default()
        }));
        assert_eq!(terms["accepted"], json!(true));
    }
}
