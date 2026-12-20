use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};
use crate::props::TableQuery;
use crate::{Icon, IconNodes, Resource};

/// A choice among options, or among the records of a related model.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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
    /// Whether, in a list's items, the options that another item of the list chose are shown but
    /// can't be chosen.
    #[serde(default, skip_serializing_if = "is_false")]
    pub distinct_sibling_options: bool,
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
    pub min_items: Option<u32>,
    /// The most options that a multiple select takes.
    pub max_items: Option<u32>,
    /// The relationship whose related records are the options, when the field edits one.
    pub relationship: Option<Relationship>,
    /// The fields whose values the options depend on, which the renderer loads them for from the
    /// field-options endpoint.
    pub options_from: Option<OptionsFrom>,
    /// The codes that are the options, such as every country's.
    pub options_source: Option<OptionsSource>,
    /// Whether the server finds the options as the user types, from the field-options endpoint's
    /// `?search=`, rather than the select holding them. With `optionsFrom`, each search carries the
    /// values of those fields as `parent`, the select offers nothing while one of them has no value,
    /// and a change of one clears the choice, as the type of a polymorphic relation does its record.
    #[serde(default, skip_serializing_if = "is_false")]
    pub search_results: bool,
    /// How long, in milliseconds, the user's typing pauses before a search goes to the server.
    pub search_debounce: Option<u32>,
    /// The text shown while the first options load, in place of the catalog's.
    pub loading_message: Option<String>,
    /// The text shown while a search runs, in place of the catalog's.
    pub searching_message: Option<String>,
    /// The text shown when a search finds no option, in place of the catalog's.
    pub no_search_results_message: Option<String>,
    /// The text shown when there is no option to choose at all, in place of the catalog's.
    pub no_options_message: Option<String>,
    /// The text that invites the user to type, shown while the search is empty, in place of the
    /// catalog's.
    pub search_prompt: Option<String>,
    /// Whether the user can't go back to no choice once one is made, even on a nullable column.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_selectable_placeholder: bool,
    /// The side that the list opens on. Without one, it opens below, or above where there is no room
    /// below.
    pub position: Option<SelectPosition>,
    /// Whether an option's label that is wider than the list is cut short rather than wrapped.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_option_label_wrapping: bool,
    /// Text shown before the select.
    pub prefix: Option<String>,
    /// Text shown after the select.
    pub suffix: Option<String>,
    /// An icon shown before the select, after the prefix.
    pub prefix_icon: Option<Icon>,
    /// An icon shown after the select, before the suffix.
    pub suffix_icon: Option<Icon>,
    /// Whether the user orders the chosen options of a multiple select, which the field writes in
    /// that order.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reorderable: bool,
    /// Whether the user may create a related record in a modal, through the related resource's
    /// form, which the field's option-form endpoint serves and saves, and choose it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub create_option_form: bool,
    /// Whether the user may edit the chosen related record in a modal, through the related resource's
    /// form, which the field's option-form endpoint serves and saves.
    #[serde(default, skip_serializing_if = "is_false")]
    pub edit_option_form: bool,
    /// Whether the user may choose from the related resource's table in a modal, with its search, sort,
    /// filters and tabs, which the field's table endpoint serves.
    #[serde(default, skip_serializing_if = "is_false")]
    pub table_select: bool,
    /// The modals that the record select of a polymorphic relation opens for each of its types, by the
    /// morph name that the type field holds: the select offers the chosen type's alone, and its
    /// option-form and table endpoints take the type as `parent`. A type that offers the user none is
    /// left out.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub type_modals: BTreeMap<String, OptionModals>,
}

builtin!(Select);

/// The modals that a [`Select`] opens for one type of a polymorphic relation, as its own
/// `create_option_form`, `edit_option_form` and `table_select` do for its one related model.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionModals {
    /// Whether the user may create a record of the type in a modal, through its resource's form, and
    /// choose it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub create_option_form: bool,
    /// Whether the user may edit the chosen record of the type in a modal, through its resource's form.
    #[serde(default, skip_serializing_if = "is_false")]
    pub edit_option_form: bool,
    /// Whether the user may choose from the type's resource's table in a modal.
    #[serde(default, skip_serializing_if = "is_false")]
    pub table_select: bool,
}

/// The side that the list of a [`Select`] opens on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SelectPosition {
    /// Above the select.
    Top,
    /// Below the select.
    Bottom,
}

/// The fields whose values the options of a [`Select`] depend on: one field, sent to the
/// field-options endpoint as `?parent=3`, or several, sent as `?parent[]=3&parent[]=en` in their
/// order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OptionsFrom {
    /// The name of the one field.
    Field(String),
    /// The names of the fields, in order.
    Fields(Vec<String>),
}

/// The codes of a standard that a [`Select`] offers. The renderer names each in the viewer's language
/// and sorts them by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionsSource {
    /// The standard that the codes come from.
    pub kind: CodeKind,
    /// The codes that the select offers. The value may be another that the server takes, such as a
    /// time zone's former name, which the renderer names too.
    pub codes: Vec<String>,
    /// Those of `codes` that show first, in this order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub preferred: Vec<String>,
}

/// The standard that a code comes from. The renderer writes the code's name in the viewer's language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CodeKind {
    /// A name of the IANA time zone database, such as `Asia/Ho_Chi_Minh`, shown with its offset from
    /// UTC.
    TimeZone,
    /// A two-letter country code of ISO 3166-1, such as `VN`.
    Country,
    /// A three-letter currency code of ISO 4217, such as `VND`.
    Currency,
    /// A BCP 47 language tag, such as `vi` or `pt-BR`.
    Language,
}

/// Options of a [`Select`] or a [`CheckboxList`](super::CheckboxList) shown under a heading.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionGroup {
    /// The group's heading in the list of options.
    pub label: String,
    /// The options in the group, in order.
    pub options: Vec<SelectOption>,
}

/// One option of a [`Select`]. The value is the text the browser sends for it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectOption {
    /// The value that the field submits.
    pub value: String,
    /// The option's text.
    pub label: String,
    /// A line under the label that says more of the option.
    pub description: Option<String>,
    /// The icon before the label.
    pub icon: Option<Icon>,
    /// The URL of the image before the label, such as a person's avatar.
    pub image: Option<String>,
    /// The value of the option that this one sits under: in a tree, its parent's, or none at the tree's
    /// root, and among the option labels of a list's items, the type of a polymorphic relation's record,
    /// since records of two types may share a key.
    pub parent: Option<String>,
}

impl SelectOption {
    /// The option of `value`, labelled `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            ..Self::default()
        }
    }
}

/// The related model that a [`Select`] chooses a record of.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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

/// The modal of a [`Select`]'s option form: the form of the related resource that creates a record
/// to choose, or edits the chosen one, as the user may see it, which the field's option-form
/// endpoint serves.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionForm {
    /// The modal's heading, such as "Create tag".
    pub heading: String,
    /// The related resource's slug, which the form's file fields upload for.
    pub resource: String,
    /// The related resource's URL, under which the form's own relationship selects search.
    pub resource_url: String,
    /// The form.
    pub form: crate::Form,
    /// The drawings of the icons that the form names.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
    /// The record that the form edits, by field, without the fields that the user may not see, or
    /// none for a create.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub record: Option<Option<serde_json::Value>>,
    /// The route key of the record that the form edits, which its file fields upload for, or none
    /// for a create.
    pub record_key: Option<String>,
    /// The labels of the records that the edited record's relationship fields have chosen.
    #[serde(default)]
    pub option_labels: crate::props::OptionLabels,
    /// The URLs of the files that the edited record's file fields hold.
    #[serde(default)]
    pub file_urls: crate::props::FileUrls,
    /// The signed URLs that download the files of the edited record's `downloadable` fields, under their
    /// original names where the field keeps them.
    #[serde(default)]
    pub download_urls: crate::props::FileUrls,
}

/// The table that a [`Select`] with `table_select` opens in a modal: the related resource's schema, as
/// the user may see it, and a page of the records that the select offers, which the field's table
/// endpoint serves for the table's query.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SelectTable {
    /// The related resource, without its form, its infolist and its actions.
    pub resource: Resource,
    /// The page of records that the table's query asks for.
    pub records: serde_json::Value,
    /// The option of each record of the page, in the page's order: the value that choosing the record
    /// writes, and how the select shows it.
    pub options: Vec<SelectOption>,
    /// The table's search, sort, filters, tab and page.
    pub query: TableQuery,
    /// The drawings of the icons that the records' cells name, from the closures of the columns.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub record_icon_nodes: IconNodes,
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
        assert_eq!(author.props["columnSpan"], json!({ "default": 1 }));
        assert_eq!(author.props["relationship"], json!({ "titleAttribute": "name" }));
        for absent in [
            "nullable",
            "options",
            "searchable",
            "multiple",
            "reorderable",
            "createOptionForm",
        ] {
            assert!(!author.props.contains_key(absent), "{absent}");
        }
        let priority = round_trip(BuiltinComponent::Select(Select {
            field: field("priority"),
            options: [("2", "High"), ("1", "Low")]
                .map(|(value, label)| SelectOption::new(value, label))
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

    #[test]
    fn rich_options_and_the_lists_presentation_round_trip() {
        let reviewer = round_trip(BuiltinComponent::Select(Select {
            field: field("reviewer_id"),
            options: vec![SelectOption {
                description: Some("ann@example.com".into()),
                icon: Some(Icon::User),
                image: Some("/storage/avatars/ann.png".into()),
                ..SelectOption::new("7", "Ann")
            }],
            search_debounce: Some(500),
            no_search_results_message: Some("No reviewers found.".into()),
            without_selectable_placeholder: true,
            position: Some(SelectPosition::Top),
            without_option_label_wrapping: true,
            prefix_icon: Some(Icon::User),
            create_option_form: true,
            table_select: true,
            ..Select::default()
        }));
        assert_eq!(
            reviewer["options"][0],
            json!({
                "value": "7",
                "label": "Ann",
                "description": "ann@example.com",
                "icon": "user",
                "image": "/storage/avatars/ann.png",
            })
        );
        assert_eq!(reviewer["searchDebounce"], 500);
        assert_eq!(reviewer["position"], "top");
        assert_eq!(reviewer["withoutSelectablePlaceholder"], true);
        assert_eq!(reviewer["withoutOptionLabelWrapping"], true);
        assert_eq!(reviewer["createOptionForm"], true);
        assert_eq!(reviewer["tableSelect"], true);
        assert!(reviewer.get("editOptionForm").is_none());
    }
}
