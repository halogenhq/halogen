use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

/// The records of one resource that a global search found, under the resource's plural model label.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GlobalSearchResultGroup {
    /// The resource's slug.
    pub resource: String,
    /// The resource's navigation label, as its sidebar item names it, as "Blog Posts".
    pub label: String,
    /// The records found, in the order the resource's query returned them.
    pub results: Vec<GlobalSearchResult>,
}

/// A record that a global search found: what the resource chose to show of it, and never the record
/// itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GlobalSearchResult {
    /// The record's title.
    pub title: String,
    /// The page the result opens: the record's View or Edit page, or the resource's own URL for it.
    pub url: String,
    /// The lines under the title, in order, as "Author: Ann".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub details: Vec<GlobalSearchResultDetail>,
    /// The links beside the result.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<GlobalSearchResultAction>,
}

/// A line under a global search result's title.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct GlobalSearchResultDetail {
    /// What the value is, as "Author".
    pub label: String,
    /// The value.
    pub value: String,
}

/// A link beside a global search result, from a URL action of the resource.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GlobalSearchResultAction {
    /// The action's name, unique among the result's actions.
    pub name: String,
    /// The link's text.
    pub label: String,
    /// The URL it opens, relative or of a scheme that the panel links to.
    pub url: String,
    /// Whether it opens in a new tab.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub should_open_url_in_new_tab: bool,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn a_group_carries_its_results_titles_urls_details_and_links() {
        let group = GlobalSearchResultGroup {
            resource: "posts".into(),
            label: "Posts".into(),
            results: vec![GlobalSearchResult {
                title: "Rust 2.0 release notes".into(),
                url: "/admin/posts/1/edit".into(),
                details: vec![GlobalSearchResultDetail {
                    label: "Author".into(),
                    value: "Ann".into(),
                }],
                actions: vec![GlobalSearchResultAction {
                    name: "view-on-blog".into(),
                    label: "View on blog".into(),
                    url: "https://forge.example/rust-2".into(),
                    should_open_url_in_new_tab: true,
                }],
            }],
        };
        assert_eq!(
            round_trip(group),
            json!({
                "resource": "posts",
                "label": "Posts",
                "results": [{
                    "title": "Rust 2.0 release notes",
                    "url": "/admin/posts/1/edit",
                    "details": [{ "label": "Author", "value": "Ann" }],
                    "actions": [{
                        "name": "view-on-blog",
                        "label": "View on blog",
                        "url": "https://forge.example/rust-2",
                        "shouldOpenUrlInNewTab": true,
                    }],
                }],
            })
        );
    }
}
