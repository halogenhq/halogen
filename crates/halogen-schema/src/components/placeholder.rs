use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::FieldBase;

/// Read-only text under a label, which writes nothing: its `content`, or else the record's value of
/// the attribute it is named after.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Placeholder {
    #[serde(flatten)]
    pub field: FieldBase,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

builtin!(Placeholder);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let notice = round_trip(BuiltinComponent::Placeholder(Placeholder {
            field: field("notice"),
            content: Some("Posts go live once published.".into()),
        }));
        assert_eq!(notice["component"], json!("Placeholder"));
        assert_eq!(notice["content"], json!("Posts go live once published."));

        let created = round_trip(BuiltinComponent::Placeholder(Placeholder {
            field: field("created_at"),
            content: None,
        }));
        assert!(created.get("content").is_none());
    }
}
