use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, Responsive, is_false};
use crate::{Component, Expr, Operation};

/// Lays out components in its own columns, without any chrome: one unless `columns` sets more.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Group {
    /// The number of columns at each size of their container, one below the first size that sets them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// How many of its parent's grid columns the group spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the group starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the group sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the group is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// `false` when the group keeps the fixed width of an aside in its `Flex` row, rather than
    /// taking the room that the row leaves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grow: Option<bool>,
    /// Whether the fields inside put their labels beside their inputs, unless a nested layout says
    /// otherwise, from the `sm` container size up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline_label: bool,
    /// The fields and layouts inside the group.
    pub children: Vec<Component>,
}

builtin!(Group);

/// Where a component that writes nothing itself, such as a layout, is shown: the pages that hide
/// it, and the conditions over the form's values that show or hide it. Its fields carry them too, so
/// that a field it hides submits nothing. A layout whose every component hides hides too.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Visibility {
    /// The pages that leave the layout out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_on: Vec<Operation>,
    /// Shows the component only while the condition holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_when: Option<Expr>,
    /// Hides the component while the condition holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden_when: Option<Expr>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, TextInput};

    #[test]
    fn round_trips_without_what_it_leaves_unset() {
        let group = round_trip(BuiltinComponent::Group(Group {
            columns: 2.into(),
            visibility: Visibility {
                hidden_on: vec![Operation::Create],
                visible_when: Some(Expr::IsTrue {
                    field: "published".into(),
                }),
                hidden_when: None,
            },
            children: vec![
                TextInput {
                    field: field("title"),
                    ..TextInput::default()
                }
                .into(),
            ],
            ..Group::default()
        }));
        assert_eq!(group["component"], json!("Group"));
        assert_eq!(group["columns"], json!({ "default": 2 }));
        assert_eq!(group["hiddenOn"], json!(["create"]));
        assert_eq!(group["visibleWhen"], json!({ "op": "isTrue", "field": "published" }));
        assert_eq!(group["children"][0]["name"], json!("title"));
        for absent in ["columnSpan", "columnStart", "hiddenWhen"] {
            assert!(group.get(absent).is_none(), "{absent}");
        }
        assert_eq!(
            round_trip(BuiltinComponent::Group(Group::default())),
            json!({ "component": "Group", "children": [] })
        );
    }
}
