use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, ColumnSpan, is_false};
use crate::{Component, Icon};

/// Tabs that show one of their `Tab`s' components at a time, with the tabs listed above them, or
/// beside them when `vertical`. The page keeps the open tab's `key` in the `tab` query string, and
/// marks each tab whose fields have errors.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Tabs {
    /// Whether the tabs read down a list beside their content, rather than across above it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub vertical: bool,
    /// How many of its parent's grid columns the tabs span. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// The column of its parent's grid that the tabs start at.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_start: Breakpoints<u8>,
    /// Whether the fields inside put their labels beside their inputs, unless a nested layout says
    /// otherwise, from the `sm` breakpoint up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline_label: bool,
    /// The tabs: `Tab` components.
    pub children: Vec<Component>,
}

builtin!(Tabs);

/// One tab of [`Tabs`], whose components are laid out like the form's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    /// The tab's value in the `tab` query string: the slug of its label.
    pub key: String,
    /// The tab's text.
    pub label: String,
    /// The icon before the tab's text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The fields, entries and layouts of the tab.
    pub children: Vec<Component>,
}

builtin!(Tab);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, TextInput};

    #[test]
    fn round_trips_with_its_tabs() {
        let tabs = BuiltinComponent::Tabs(Tabs {
            vertical: true,
            column_span: Breakpoints::all(ColumnSpan::Columns(2)),
            column_start: Breakpoints::default(),
            inline_label: true,
            children: vec![
                Tab {
                    key: "details".into(),
                    label: "Details".into(),
                    icon: Some(Icon::Info),
                    children: vec![
                        TextInput {
                            field: field("title"),
                            ..TextInput::default()
                        }
                        .into(),
                    ],
                }
                .into(),
                Tab {
                    key: "seo".into(),
                    label: "SEO".into(),
                    ..Tab::default()
                }
                .into(),
            ],
        });
        let json = round_trip(tabs.clone());
        assert_eq!(
            json,
            json!({
                "component": "Tabs",
                "vertical": true,
                "columnSpan": { "default": 2 },
                "inlineLabel": true,
                "children": [
                    {
                        "component": "Tab",
                        "key": "details",
                        "label": "Details",
                        "icon": "info",
                        "children": [{ "component": "TextInput", "name": "title", "label": "Label", "required": false }],
                    },
                    { "component": "Tab", "key": "seo", "label": "SEO", "children": [] },
                ],
            })
        );
        assert_eq!(serde_json::to_value(Component::from(tabs)).unwrap(), json);
        assert_eq!(
            round_trip(BuiltinComponent::Tabs(Tabs::default())),
            json!({ "component": "Tabs", "children": [] })
        );
    }
}
