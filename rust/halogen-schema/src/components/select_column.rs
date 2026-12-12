use serde::{Deserialize, Serialize};

use super::{ColumnBase, Relationship, SelectOption, is_false};

/// A column whose cell is a select that writes the record's column, through the column-update
/// endpoint, as an option is chosen: one of `options`, or with `relationship`, one of a related
/// model's records.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// The options, in the order they are shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// The related model whose records the cell chooses from, in place of `options`: the
    /// column-options endpoint serves them a page at a time as the user searches, and each row's
    /// cell state labels the record that its value keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relationship: Option<Relationship>,
    /// The values of the options that are shown but can't be chosen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_options: Vec<String>,
    /// Whether the user can filter the options by typing.
    #[serde(default, skip_serializing_if = "is_false")]
    pub searchable_options: bool,
    /// Whether the column takes `null`, which the cell sends when the choice is cleared.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The text shown while nothing is chosen, in place of the catalog's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// Whether the user can't go back to no choice once one is made, even on a nullable column.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_selectable_placeholder: bool,
    /// Whether the cell shows the new value only once the server saved it, rather than at once.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_optimistic: bool,
}

builtin_column!(SelectColumn);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinColumn;
    use crate::components::column::column;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let status = round_trip(BuiltinColumn::SelectColumn(SelectColumn {
            column: column("status"),
            options: vec![
                SelectOption::new("pending", "Pending"),
                SelectOption::new("spam", "Spam"),
            ],
            disabled_options: vec!["spam".into()],
            ..SelectColumn::default()
        }));
        assert_eq!(status["component"], json!("SelectColumn"));
        assert_eq!(status["options"][1]["value"], json!("spam"));
        assert_eq!(status["disabledOptions"], json!(["spam"]));
        assert!(status.get("searchableOptions").is_none());
        assert!(status.get("relationship").is_none());
    }

    #[test]
    fn a_relationship_names_the_related_title() {
        let category = round_trip(BuiltinColumn::SelectColumn(SelectColumn {
            column: column("category_id"),
            relationship: Some(Relationship {
                title_attribute: "name".into(),
                ..Relationship::default()
            }),
            searchable_options: true,
            ..SelectColumn::default()
        }));
        assert_eq!(category["relationship"], json!({ "titleAttribute": "name" }));
        assert!(category.get("options").is_none());
    }
}
