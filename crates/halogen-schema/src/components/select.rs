use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A choice among options, or among the records of a related model.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Select {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends when the choice is cleared.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The options, in the order they are shown, before those of the groups.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// The options shown under a heading, in the order they are shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub option_groups: Vec<OptionGroup>,
    /// The values of the options that are shown but can't be chosen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_options: Vec<String>,
    /// Whether the options are `true` and `false`, which the renderer labels with the catalog's
    /// `values.true` and `values.false` and sends as booleans.
    #[serde(default, skip_serializing_if = "is_false")]
    pub boolean: bool,
    /// Whether the user can filter the options by typing.
    #[serde(default, skip_serializing_if = "is_false")]
    pub searchable: bool,
    /// Whether the user chooses several options, which the field writes as a list.
    #[serde(default, skip_serializing_if = "is_false")]
    pub multiple: bool,
    /// The fewest options that a multiple select takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_items: Option<u32>,
    /// The most options that a multiple select takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_items: Option<u32>,
    /// The relationship whose related records are the options, when the field edits one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relationship: Option<Relationship>,
    /// The fields whose values the options depend on, which the renderer loads them for from the
    /// field-options endpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options_from: Option<OptionsFrom>,
}

builtin!(Select);

/// The fields whose values the options of a [`Select`] depend on: one field, sent to the
/// field-options endpoint as `?parent=3`, or several, sent as `?parent[]=3&parent[]=en` in their
/// order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(untagged)]
pub enum OptionsFrom {
    /// The name of the one field.
    Field(String),
    /// The names of the fields, in order.
    Fields(Vec<String>),
}

/// Options of a [`Select`] shown under a heading.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct OptionGroup {
    /// The group's heading in the list of options.
    pub label: String,
    /// The options in the group, in order.
    pub options: Vec<SelectOption>,
}

/// One option of a [`Select`]. The value is the text the browser sends for it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SelectOption {
    /// The value that the field submits.
    pub value: String,
    /// The option's text.
    pub label: String,
}

/// The related model that a [`Select`] chooses a record of.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Relationship {
    /// The related model's column that labels each option.
    pub title_attribute: String,
    /// Whether the renderer loads the first options as the field mounts, rather than when it opens.
    #[serde(default, skip_serializing_if = "is_false")]
    pub preload: bool,
    /// Whether the options leave out the record being edited, whose route key the renderer sends
    /// as `record`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub ignore_record: bool,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, ColumnSpan, Component};

    #[test]
    fn round_trips_and_converts_into_an_open_component() {
        let author = Component::from(Select {
            field: FieldBase {
                column_span: ColumnSpan::Columns(1).into(),
                ..field("author_id")
            },
            relationship: Some(Relationship {
                title_attribute: "name".into(),
                ..Relationship::default()
            }),
            ..Select::default()
        });
        assert_eq!(author.component, "Select");
        assert_eq!(author.props["columnSpan"], json!({ "sm": 1 }));
        assert_eq!(author.props["relationship"], json!({ "titleAttribute": "name" }));
        for absent in ["nullable", "options", "searchable", "multiple"] {
            assert!(!author.props.contains_key(absent), "{absent}");
        }
        let priority = round_trip(BuiltinComponent::Select(Select {
            field: field("priority"),
            options: [("2", "High"), ("1", "Low")]
                .map(|(value, label)| SelectOption {
                    value: value.into(),
                    label: label.into(),
                })
                .into(),
            searchable: true,
            multiple: true,
            ..Select::default()
        }));
        assert_eq!(
            priority["options"],
            json!([{ "value": "2", "label": "High" }, { "value": "1", "label": "Low" }]),
            "options keep their order, whatever their values"
        );
        assert_eq!(
            (&priority["searchable"], &priority["multiple"]),
            (&json!(true), &json!(true))
        );
    }
}
