use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoint, Breakpoints, ColumnSpan, Visibility};
use crate::Component;

/// Lays out its components in a row from the breakpoint `from` up, and under one another below it.
/// In the row, a component whose `grow` is `false` keeps the fixed width of an aside, and the others
/// share the room that is left, as a main column and a sidebar do.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Flex {
    /// The breakpoint from which the components sit in a row. Without it, they always do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Breakpoint>,
    /// How many of its parent's grid columns the row spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// The column of its parent's grid that the row starts at.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_start: Breakpoints<u8>,
    /// When the row is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// The components of the row, in order.
    pub children: Vec<Component>,
}

builtin!(Flex);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, Group, Section};

    #[test]
    fn round_trips_with_a_main_column_and_an_aside() {
        let flex = round_trip(BuiltinComponent::Flex(Flex {
            from: Some(Breakpoint::Lg),
            children: vec![
                Group::default().into(),
                Section {
                    heading: "Publishing".into(),
                    grow: Some(false),
                    ..Section::default()
                }
                .into(),
            ],
            ..Flex::default()
        }));
        assert_eq!(
            flex,
            json!({
                "component": "Flex",
                "from": "lg",
                "children": [
                    { "component": "Group", "children": [] },
                    { "component": "Section", "heading": "Publishing", "grow": false, "children": [] },
                ],
            })
        );
        assert_eq!(
            round_trip(BuiltinComponent::Flex(Flex::default())),
            json!({ "component": "Flex", "children": [] })
        );
    }
}
