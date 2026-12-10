use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, Responsive, Visibility};

/// The place among a page's components where the user's AI access shows: their personal access
/// tokens, with New token and Revoke, and the AI clients that they connected. The page sends the
/// state as its `aiAccess` prop, which the component draws. It writes nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AiAccess {
    /// How many of its parent's grid columns the section spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the section starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the section sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the section is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
}

builtin!(AiAccess);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        assert_eq!(
            round_trip(BuiltinComponent::AiAccess(AiAccess::default())),
            json!({ "component": "AiAccess" })
        );
    }
}
