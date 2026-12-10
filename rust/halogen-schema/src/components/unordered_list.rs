use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, Responsive, Visibility};

/// A bulleted list of lines among a form's components, which writes nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct UnorderedList {
    /// The lines, in order.
    pub items: Vec<String>,
    /// How many of its parent's grid columns the list spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the list starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the list sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the list is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
}

builtin!(UnorderedList);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let list = round_trip(BuiltinComponent::UnorderedList(UnorderedList {
            items: vec!["Proofread the stories.".into(), "Send a test.".into()],
            ..UnorderedList::default()
        }));
        assert_eq!(
            list,
            json!({ "component": "UnorderedList", "items": ["Proofread the stories.", "Send a test."] })
        );
    }
}
