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
    /// How the trigger shows, when not as its place shows actions: a link in a table's rows, a
    /// button in a page's header, an item in a group's menu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<ActionView>,
    /// The trigger's tooltip. An icon button shows its label there unless this sets another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
    pub requires_confirmation: bool,
    /// The components of the modal that collects the action's input before it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<Vec<Component>>,
    /// The page the action opens instead of running on the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Whether the action's URL opens in a new tab.
    #[serde(default, skip_serializing_if = "is_false")]
    pub should_open_url_in_new_tab: bool,
    /// Whether a notification's action marks the notification as read before it opens its URL.
    #[serde(default, skip_serializing_if = "is_false")]
    pub should_mark_as_read: bool,
    /// Whether a notification's action marks the notification as unread.
    #[serde(default, skip_serializing_if = "is_false")]
    pub should_mark_as_unread: bool,
    /// The modal's heading, which defaults to the action's label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_heading: Option<String>,
    /// The text under the heading, which a confirmation defaults to asking whether to go on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_description: Option<String>,
    /// The label of the button that runs the action: "Confirm" for a confirmation, "Submit" otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_submit_action_label: Option<String>,
    /// The icon beside the heading, which a confirmation defaults to a warning sign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_icon: Option<Icon>,
    /// How wide the modal is at most: `md` for a confirmation or a slide-over, `2xl` for a modal with
    /// fields.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_width: Option<ModalWidth>,
    /// Whether the modal slides over from the side of the page, rather than opening in its middle.
    #[serde(default, skip_serializing_if = "is_false")]
    pub slide_over: bool,
    /// Whether the action shows its page, such as the record's View page, in a modal over the current
    /// page instead of going to it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub in_modal: bool,
    /// Whether a bulk action clears the selection once it has run.
    #[serde(default, skip_serializing_if = "is_false")]
    pub deselect_records_after_completion: bool,
    /// Whether the action runs on the queue, reporting its progress, rather than during the request.
    /// Always false in v1, which runs every action during the request.
    #[serde(default, skip_serializing_if = "is_false")]
    pub queued: bool,
    /// The keyboard shortcuts that run the action, such as `mod+s`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_bindings: Vec<String>,
}

/// The name of one of Halogen's built-in actions, which the renderer shows in the panel's own words.
/// `EditAction` and `ViewAction` lead to a record's pages, `DeleteAction` deletes a record, and
/// `DeleteBulkAction`, named `delete` among the bulk actions, deletes the selected records. A
/// relation manager's table also creates a related record (`CreateAction`), links one
/// (`AttachAction`, `AssociateAction`) and unlinks one (`DetachAction`, `DissociateAction`). Any
/// other action's name is the host's, which the renderer can't know, and which can't be one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum BuiltinActionName {
    Edit,
    View,
    Delete,
    Create,
    Attach,
    Detach,
    Associate,
    Dissociate,
}

impl BuiltinActionName {
    pub const ALL: [Self; 8] = [
        Self::Edit,
        Self::View,
        Self::Delete,
        Self::Create,
        Self::Attach,
        Self::Detach,
        Self::Associate,
        Self::Dissociate,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Edit => "edit",
            Self::View => "view",
            Self::Delete => "delete",
            Self::Create => "create",
            Self::Attach => "attach",
            Self::Detach => "detach",
            Self::Associate => "associate",
            Self::Dissociate => "dissociate",
        }
    }
}

/// How an action's trigger shows, as Filament's `button()`, `link()` and `iconButton()` set it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ActionView {
    Button,
    Link,
    /// The icon alone, named by the label, which is also its tooltip unless another is set.
    IconButton,
}

/// How wide a modal is at most, by Tailwind's names for the sizes, as Filament's `Width` names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub enum ModalWidth {
    #[serde(rename = "sm")]
    Small,
    #[serde(rename = "md")]
    Medium,
    #[serde(rename = "lg")]
    Large,
    #[serde(rename = "xl")]
    ExtraLarge,
    #[serde(rename = "2xl")]
    TwoExtraLarge,
    #[serde(rename = "3xl")]
    ThreeExtraLarge,
    #[serde(rename = "4xl")]
    FourExtraLarge,
    #[serde(rename = "5xl")]
    FiveExtraLarge,
    #[serde(rename = "6xl")]
    SixExtraLarge,
    #[serde(rename = "7xl")]
    SevenExtraLarge,
    /// As wide as the page.
    #[serde(rename = "full")]
    Full,
}

/// Actions shown together in one dropdown menu, whose trigger is an icon button, or for bulk
/// actions a button, unless `view` sets another.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ActionGroup {
    pub group: Vec<Action>,
    /// The trigger's label, which defaults to "Open actions", or for bulk actions "Bulk actions".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The trigger's icon, which defaults to an ellipsis on an icon button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<ActionView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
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

/// What an action is on one record, which the page receives per record beside the schema. A record
/// that hides an action has no state for it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RecordActionState {
    /// Whether the record shows the action disabled.
    #[serde(default, skip_serializing_if = "is_false")]
    pub disabled: bool,
    /// Why the action is disabled, such as the policy's denial.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
    /// The page that a URL action opens for the record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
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
            should_open_url_in_new_tab: true,
            should_mark_as_read: true,
            should_mark_as_unread: true,
            modal_heading: Some("Publish the post?".into()),
            modal_description: Some("Readers see it at once.".into()),
            modal_submit_action_label: Some("Publish".into()),
            modal_icon: Some(Icon::Send),
            modal_width: Some(ModalWidth::TwoExtraLarge),
            slide_over: true,
            in_modal: true,
            deselect_records_after_completion: true,
            queued: true,
            key_bindings: vec!["mod+p".into()],
            ..publish()
        }));
        assert_eq!(action["icon"], json!("send"));
        assert_eq!(action["schema"], json!([]));
        assert_eq!(action["shouldOpenUrlInNewTab"], json!(true));
        assert_eq!(action["shouldMarkAsRead"], json!(true));
        assert_eq!(action["shouldMarkAsUnread"], json!(true));
        assert_eq!(action["modalSubmitActionLabel"], json!("Publish"));
        assert_eq!(action["modalIcon"], json!("send"));
        assert_eq!(action["modalWidth"], json!("2xl"));
        assert_eq!(action["slideOver"], json!(true));
        assert_eq!(action["inModal"], json!(true));
        assert_eq!(action["deselectRecordsAfterCompletion"], json!(true));
        assert_eq!(action["queued"], json!(true));
        assert_eq!(action["keyBindings"], json!(["mod+p"]));
    }

    #[test]
    fn the_builtin_names_are_their_wire_names() {
        for name in BuiltinActionName::ALL {
            assert_eq!(serde_json::to_value(name).unwrap(), json!(name.as_str()));
        }
    }

    #[test]
    fn an_action_carries_how_its_trigger_shows() {
        let action = round_trip(ActionItem::from(Action {
            view: Some(ActionView::IconButton),
            tooltip: Some("Publish it".into()),
            ..publish()
        }));
        assert_eq!(action["view"], json!("iconButton"));
        assert_eq!(action["tooltip"], json!("Publish it"));
    }

    #[test]
    fn a_group_holds_its_actions() {
        let group = round_trip(ActionItem::Group(ActionGroup {
            group: vec![publish()],
            ..ActionGroup::default()
        }));
        assert_eq!(group, json!({ "group": [round_trip(ActionItem::from(publish()))] }));

        let labelled = round_trip(ActionItem::Group(ActionGroup {
            group: vec![publish()],
            label: Some("More".into()),
            icon: Some(Icon::Send),
            view: Some(ActionView::Button),
            ..ActionGroup::default()
        }));
        assert_eq!(labelled["label"], json!("More"));
        assert_eq!(labelled["view"], json!("button"));
    }

    #[test]
    fn a_record_state_leaves_out_what_it_does_not_set() {
        assert_eq!(round_trip(RecordActionState::default()), json!({}));
        let state = RecordActionState {
            disabled: true,
            tooltip: Some("Not yours.".into()),
            url: Some("/blog/hello".into()),
        };
        assert_eq!(
            round_trip(state),
            json!({ "disabled": true, "tooltip": "Not yours.", "url": "/blog/hello" })
        );
    }
}
