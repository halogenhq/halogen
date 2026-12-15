//! A file field's uploads: what an upload is for, the request that sends the file and the token
//! that it answers.

use serde::{Deserialize, Serialize};

/// What an upload is for, which its token binds to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UploadTarget {
    /// A resource's form, on the edit page of the record `record`, or the modal of its action
    /// `action`, on the record `record` for an action that runs on one.
    Resource {
        /// The resource's slug.
        resource: String,
        /// The route key of the record that the form edits or the action runs on.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        record: Option<String>,
        /// The action's name, such as `upload-slides`, or a footer action's after its parent's, as
        /// `publish.schedule-post`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        action: Option<String>,
    },
    /// A page's form by its path under the panel, or the modal of one of a schema page's header
    /// actions.
    Page {
        /// A schema page's slug, a record page's path on its record, as `posts/12/seo-preview`, or
        /// empty for the panel's home dashboard.
        page: String,
        /// The name of the page's header action.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        action: Option<String>,
    },
}

/// The multipart form of `POST {panel}/uploads`, beside its `file`: what the upload is for and the
/// field that takes the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadRequest {
    /// What the upload is for.
    #[serde(flatten)]
    pub target: UploadTarget,
    /// The field's path, such as `cover`, a repeater item's `speakers.headshot` or a builder block's
    /// `sections.sponsor.logo`.
    pub field: String,
}

/// What an upload answers: the token that the form submits in the file's place, opaque to the
/// browser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UploadToken {
    /// The token.
    pub token: String,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_target_reads_as_a_resources_or_a_pages() {
        let resource: UploadRequest =
            serde_json::from_value(json!({ "resource": "posts", "record": "12", "field": "cover" })).unwrap();
        assert_eq!(
            resource.target,
            UploadTarget::Resource {
                resource: "posts".into(),
                record: Some("12".into()),
                action: None,
            }
        );
        let page: UploadRequest =
            serde_json::from_value(json!({ "page": "", "action": "import", "field": "file" })).unwrap();
        assert_eq!(
            page.target,
            UploadTarget::Page {
                page: String::new(),
                action: Some("import".into()),
            }
        );
        assert_eq!(
            serde_json::to_value(&resource).unwrap(),
            json!({ "resource": "posts", "record": "12", "field": "cover" })
        );
    }
}
