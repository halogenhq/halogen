use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, ColumnSpan, is_false};
use crate::Component;

/// A titled group of components, which the user can collapse when it is `collapsible`. Its
/// components are laid out like the form's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Section {
    /// The section's heading.
    pub heading: String,
    /// The text under the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the user can collapse the section.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// Whether a collapsible section starts collapsed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsed: bool,
    /// How many of its parent's grid columns the section spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// The column of its parent's grid that the section starts at.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_start: Breakpoints<u8>,
    /// The key of an infolist's lazy section, whose entries' states the View page loads as the prop
    /// `lazyEntries.<key>` once the section becomes visible.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lazy: Option<String>,
    /// The actions under a form section's components, which its edit page shows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub footer_actions: Vec<SectionAction>,
    /// Whether the fields inside put their labels beside their inputs, unless a nested layout says
    /// otherwise, from the `sm` breakpoint up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline_label: bool,
    /// The fields, entries and layouts inside the section.
    pub children: Vec<Component>,
}

builtin!(Section);

/// An action in a form section's footer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum SectionAction {
    /// Saves the section's fields alone, as the edit page's save does, and stays on the edit page.
    SaveSection,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, TextInput, Toggle};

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
            column_start: Breakpoints {
                md: Some(2),
                ..Breakpoints::default()
            },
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
}
