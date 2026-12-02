use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use crate::components::is_false;
use crate::{Color, Component, Icon};

/// An action a user can run, on a record, on the selected records or on a page. `name` is its wire
/// ID, which the server derives from the action's type, such as `publish-selected` for
/// `PublishSelected`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Action {
    pub name: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    pub requires_confirmation: bool,
    /// The components of the modal that collects the action's input before it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<Vec<Component>>,
    /// The page the action opens instead of running on the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_heading: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_submit_action_label: Option<String>,
    /// Whether the action runs on the queue, reporting its progress, rather than during the request.
    #[serde(default, skip_serializing_if = "is_false")]
    pub queued: bool,
    /// The keyboard shortcuts that run the action, such as `mod+s`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_bindings: Vec<String>,
}

/// Actions shown together in one dropdown menu.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ActionGroup {
    pub group: Vec<Action>,
}

/// An entry of a list of actions: an action, or a group of them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(untagged)]
pub enum ActionItem {
    Action(Box<Action>),
    Group(ActionGroup),
}

impl From<Action> for ActionItem {
    fn from(action: Action) -> Self {
        Self::Action(Box::new(action))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    fn publish() -> Action {
        Action {
            name: "publish".into(),
            label: "Publish".into(),
            requires_confirmation: true,
            ..Action::default()
        }
    }

    #[test]
    fn an_action_leaves_out_what_it_does_not_set() {
        assert_eq!(
            round_trip(ActionItem::from(publish())),
            json!({ "name": "publish", "label": "Publish", "requiresConfirmation": true })
        );
    }

    #[test]
    fn an_action_carries_its_modal_url_and_shortcuts() {
        let action = round_trip(ActionItem::from(Action {
            icon: Some(Icon::Send),
            schema: Some(vec![]),
            url: Some("/admin/posts/1/preview".into()),
            modal_heading: Some("Publish the post?".into()),
            modal_description: Some("Readers see it at once.".into()),
            modal_submit_action_label: Some("Publish".into()),
            queued: true,
            key_bindings: vec!["mod+p".into()],
            ..publish()
        }));
        assert_eq!(action["icon"], json!("send"));
        assert_eq!(action["schema"], json!([]));
        assert_eq!(action["modalSubmitActionLabel"], json!("Publish"));
        assert_eq!(action["queued"], json!(true));
        assert_eq!(action["keyBindings"], json!(["mod+p"]));
    }

    #[test]
    fn a_group_holds_its_actions() {
        let group = round_trip(ActionItem::Group(ActionGroup { group: vec![publish()] }));
        assert_eq!(group["group"][0]["name"], json!("publish"));
    }
}
