use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use crate::components::is_false;
use crate::{Color, Icon, Live};

/// A group of the panel's sidebar. The items without a group form one group without a label.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NavigationGroup {
    /// The group's heading, or none for the items without a group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The icon beside the group's heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// Whether the user can collapse the group.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// The links in the group, in order.
    pub items: Vec<NavigationItem>,
}

/// A link of the panel's sidebar, such as a resource's list.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NavigationItem {
    /// The link's text.
    pub label: String,
    /// Where the link leads.
    pub url: String,
    /// The icon before the link's text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The item is active on the pages whose URL, path and query string, matches this pattern, in
    /// which `*` matches any run of characters: `/admin/posts*` covers the list and every page under it.
    pub active_pattern: String,
    /// The item's place in its group, lowest first. Items without one follow, in the panel's order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<i32>,
    /// Refreshes the badge as records change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<Live>,
}

/// A short text, such as a count, beside a navigation item's label. The badges load after the page,
/// as the optional prop `navigationBadges`, keyed by the items' URLs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NavigationBadge {
    /// The badge's text.
    pub label: String,
    /// The badge's color, `primary` when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

/// A link of the user menu, such as to the user's profile.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MenuItem {
    /// The link's text.
    pub label: String,
    /// Where the link leads.
    pub url: String,
    /// The icon before the link's text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn leaves_out_what_an_item_or_group_does_not_set() {
        let group = round_trip(NavigationGroup {
            label: None,
            icon: None,
            collapsible: false,
            items: vec![NavigationItem {
                label: "Posts".into(),
                url: "/admin/posts".into(),
                icon: Some(Icon::Newspaper),
                active_pattern: "/admin/posts*".into(),
                ..NavigationItem::default()
            }],
        });
        assert_eq!(
            group,
            json!({ "items": [{
                "label": "Posts",
                "url": "/admin/posts",
                "icon": "newspaper",
                "activePattern": "/admin/posts*",
            }] })
        );
    }

    #[test]
    fn carries_its_icon_and_its_items_sort() {
        let group = round_trip(NavigationGroup {
            label: Some("Shop".into()),
            icon: Some(Icon::ShoppingCart),
            collapsible: true,
            items: vec![NavigationItem {
                sort: Some(2),
                live: Some(Live { auto: true }),
                ..NavigationItem::default()
            }],
        });
        assert_eq!(group["icon"], json!("shopping-cart"));
        assert_eq!(group["collapsible"], json!(true));
        assert_eq!(group["items"][0]["sort"], json!(2));
        assert_eq!(group["items"][0]["live"], json!({ "auto": true }));
    }

    #[test]
    fn a_badge_leaves_out_a_color_it_does_not_set() {
        let badge = NavigationBadge {
            label: "3".into(),
            color: None,
        };
        assert_eq!(round_trip(badge), json!({ "label": "3" }));
        let badge = NavigationBadge {
            label: "3".into(),
            color: Some(Color::Warning),
        };
        assert_eq!(round_trip(badge), json!({ "label": "3", "color": "warning" }));
    }
}
