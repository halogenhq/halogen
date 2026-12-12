use serde::{Deserialize, Serialize};

use super::{ColumnSpan, EntryAction, FormAction, Responsive, Visibility, is_false};
use crate::{Component, Icon};

/// A titled group of components, which the user can collapse when it is `collapsible`. Its
/// components are laid out in its own `columns`, or else like the form's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    /// The section's heading.
    pub heading: String,
    /// The text under the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The icon before the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The columns that the section lays its components out in. Without them, it lays them out in
    /// its form's or infolist's.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// Whether the heading and the description sit beside the components, from the `md`
    /// container size up, rather than above them.
    #[serde(default, skip_serializing_if = "is_false")]
    pub aside: bool,
    /// Whether the section is drawn tighter, as one in a narrow column is.
    #[serde(default, skip_serializing_if = "is_false")]
    pub compact: bool,
    /// Whether the section is drawn with less weight than the others, on the inset surface.
    #[serde(default, skip_serializing_if = "is_false")]
    pub secondary: bool,
    /// Whether the user can collapse the section.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// Whether a collapsible section starts collapsed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsed: bool,
    /// Whether the browser remembers that the user collapsed or expanded the section, for their next
    /// visit.
    #[serde(default, skip_serializing_if = "is_false")]
    pub persist_collapsed: bool,
    /// How many of its parent's grid columns the section spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the section starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the section sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// The key of an infolist's lazy section, whose entries' states the View page loads as the prop
    /// `lazyEntries.<key>` once the section becomes visible.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lazy: Option<String>,
    /// The actions in the section's header, beside its heading: a form section's form actions, or
    /// an infolist section's record actions with their states on the record.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub header_actions: Vec<SectionHeaderAction>,
    /// The actions under a form section's components.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub footer_actions: Vec<SectionFooterAction>,
    /// When the section is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// `false` when the section keeps the fixed width of an aside in its `Flex` row, rather than
    /// taking the room that the row leaves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grow: Option<bool>,
    /// Whether the fields inside put their labels beside their inputs, unless a nested layout says
    /// otherwise, from the `sm` container size up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline_label: bool,
    /// The fields, entries and layouts inside the section.
    pub children: Vec<Component>,
}

builtin!(Section);

/// An action in a form section's footer: the built-in that saves the section alone, written as its
/// name, or a form action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SectionFooterAction {
    /// A built-in action.
    Builtin(SectionAction),
    /// A form action, which runs as a row of actions' does.
    Form(Box<FormAction>),
}

/// An action in a section's header: a form action in a form, or in an infolist, a record action
/// with its state on the record that the View page shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SectionHeaderAction {
    /// A form action, which runs on the form's state as a row of actions' does.
    Form(Box<FormAction>),
    /// A record action, which runs on the record as the View page's header's do.
    Record(Box<EntryAction>),
}

/// A built-in action in a form section's footer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SectionAction {
    /// Saves the section's fields alone, as the edit page's save does, and stays on the edit page.
    SaveSection,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::ContainerSize;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{Action, BuiltinComponent, Expr, Operation, TextInput, Toggle};

    #[test]
    fn round_trips_with_its_children() {
        let section = BuiltinComponent::Section(Section {
            heading: "Publishing".into(),
            description: Some("When readers see the post.".into()),
            collapsible: true,
            collapsed: true,
            children: vec![
                TextInput {
                    field: field("slug"),
                    ..TextInput::default()
                }
                .into(),
                Toggle {
                    field: field("published"),
                    ..Toggle::default()
                }
                .into(),
            ],
            ..Section::default()
        });
        let json = round_trip(section.clone());
        assert_eq!(
            json,
            json!({
                "component": "Section",
                "heading": "Publishing",
                "description": "When readers see the post.",
                "collapsible": true,
                "collapsed": true,
                "children": [
                    { "component": "TextInput", "name": "slug", "label": "Label", "required": false },
                    { "component": "Toggle", "name": "published", "label": "Label", "required": false },
                ],
            })
        );
        assert_eq!(serde_json::to_value(Component::from(section)).unwrap(), json);

        let plain = round_trip(BuiltinComponent::Section(Section {
            heading: "Details".into(),
            column_start: Responsive::default().at(ContainerSize::Md, 2),
            ..Section::default()
        }));
        assert_eq!(
            plain,
            json!({ "component": "Section", "heading": "Details", "columnStart": { "md": 2 }, "children": [] })
        );

        let lazy = round_trip(BuiltinComponent::Section(Section {
            heading: "Activity".into(),
            lazy: Some("activity".into()),
            ..Section::default()
        }));
        assert_eq!(
            lazy,
            json!({ "component": "Section", "heading": "Activity", "lazy": "activity", "children": [] })
        );
    }

    #[test]
    fn round_trips_with_its_options_and_actions() {
        let publish = FormAction {
            action: Action {
                name: "publish-now".into(),
                label: "Publish now".into(),
                ..Action::default()
            },
            transform: None,
        };
        let section = round_trip(BuiltinComponent::Section(Section {
            heading: "Publishing".into(),
            icon: Some(Icon::Eye),
            columns: 2.into(),
            aside: true,
            compact: true,
            secondary: true,
            persist_collapsed: true,
            header_actions: vec![SectionHeaderAction::Form(Box::new(publish.clone()))],
            footer_actions: vec![
                SectionFooterAction::Builtin(SectionAction::SaveSection),
                SectionFooterAction::Form(Box::new(publish)),
            ],
            visibility: Visibility {
                hidden_on: vec![Operation::Create],
                visible_when: Some(Expr::IsTrue {
                    field: "published".into(),
                }),
                hidden_when: None,
            },
            grow: Some(false),
            ..Section::default()
        }));
        assert_eq!(section["icon"], json!("eye"));
        assert_eq!(section["columns"], json!({ "default": 2 }));
        for flag in ["aside", "compact", "secondary", "persistCollapsed"] {
            assert_eq!(section[flag], json!(true), "{flag}");
        }
        assert_eq!(section["headerActions"][0]["name"], json!("publish-now"));
        assert_eq!(section["footerActions"][0], json!("saveSection"));
        assert_eq!(section["footerActions"][1]["label"], json!("Publish now"));
        assert_eq!(section["hiddenOn"], json!(["create"]));
        assert_eq!(section["visibleWhen"], json!({ "op": "isTrue", "field": "published" }));
        assert_eq!(section["grow"], json!(false));
    }
}
