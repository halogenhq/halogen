use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use crate::components::is_false;
use crate::{Icon, Live};

/// A group of the panel's sidebar. The items without a group form one group without a label.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NavigationGroup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// Whether the user can collapse the group.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    pub items: Vec<NavigationItem>,
}

/// A link of the panel's sidebar, such as a resource's list.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NavigationItem {
    pub label: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The item is active on the pages whose URL, path and query string, matches this pattern, in
    /// which `*` matches any run of characters: `/admin/posts*` covers the list and every page under it.
    pub active_pattern: String,
    /// A short text, such as a count, shown beside the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge_color: Option<String>,
    /// The item's place in its group, lowest first. Items without one follow, in the panel's order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<i32>,
    /// Refreshes the badge as records change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<Live>,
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
    fn carries_a_badge_its_color_and_its_sort() {
        let group = round_trip(NavigationGroup {
            label: Some("Shop".into()),
            icon: Some(Icon::ShoppingCart),
            collapsible: true,
            items: vec![NavigationItem {
                badge: Some("3".into()),
                badge_color: Some("danger".into()),
                sort: Some(2),
                live: Some(Live { auto: true }),
                ..NavigationItem::default()
            }],
        });
        assert_eq!(group["icon"], json!("shopping-cart"));
        assert_eq!(group["collapsible"], json!(true));
        assert_eq!(group["items"][0]["badgeColor"], json!("danger"));
        assert_eq!(group["items"][0]["sort"], json!(2));
        assert_eq!(group["items"][0]["live"], json!({ "auto": true }));
    }
}
