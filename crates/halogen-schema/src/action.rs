use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[cfg(test)]
use ts_rs::TS;

use crate::components::is_false;
use crate::{Alignment, Color, Component, EntryStates, Icon, Infolist, KeyBinding, Width};

/// An action a user can run, on a record, on the selected records or on a page. `name` is its wire
/// ID, which the server derives from the action's type, such as `publish-selected` for
/// `PublishSelected`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Action {
    /// The action's wire ID.
    pub name: String,
    /// The trigger's text, and the modal's heading unless `modalHeading` sets another.
    pub label: String,
    /// The trigger's icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The trigger's color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// How the trigger shows, when not as its place shows actions: a link in a table's rows, a
    /// button in a page's header, an item in a group's menu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<ActionView>,
    /// The trigger's tooltip. An icon button shows its label there unless this sets another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
    /// Whether the action asks the user to confirm before it runs.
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
    pub modal_width: Option<Width>,
    /// The color of the icon beside the heading, which defaults to the action's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_icon_color: Option<Color>,
    /// How the modal aligns its heading, description and content: at the start, or for a modal of
    /// `sm` width or less, in its center.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_alignment: Option<Alignment>,
    /// Whether the modal's heading stays in view while its content scrolls, as a slide-over's does.
    #[serde(default, skip_serializing_if = "is_false")]
    pub sticky_modal_header: bool,
    /// Whether the modal's buttons stay in view while its content scrolls, as a slide-over's do.
    #[serde(default, skip_serializing_if = "is_false")]
    pub sticky_modal_footer: bool,
    /// Whether a click outside the modal leaves it open, rather than closing it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_closing_by_clicking_away: bool,
    /// Whether the modal slides over from the side of the page, rather than opening in its middle.
    #[serde(default, skip_serializing_if = "is_false")]
    pub slide_over: bool,
    /// The side of the page that a slide-over enters from, which defaults to its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide_over_position: Option<SlideOverPosition>,
    /// The entries that the modal shows of the record, above its fields, with their states in the
    /// record's [`ActionModal`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_content: Option<Infolist>,
    /// Whether the modal opens with what the page loads for its record, as the `actionModal` prop: the
    /// input it starts from, its heading and description, or its content's entries.
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_record_modal: bool,
    /// The actions beside the modal's submit button, each of which opens its own modal over this one,
    /// starting from this modal's validated input, and runs instead of it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_footer_actions: Vec<Action>,
    /// Whether the action shows its page, such as the record's View page, in a modal over the current
    /// page instead of going to it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub in_modal: bool,
    /// Whether the action runs on no record, as a resource's list or create page runs it: at
    /// `{resource}/actions/{name}` rather than at a record's or the selection's endpoint.
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_resource_action: bool,
    /// Whether a bulk action clears the selection once it has run.
    #[serde(default, skip_serializing_if = "is_false")]
    pub deselect_records_after_completion: bool,
    /// Whether the action runs on the queue, reporting its progress, rather than during the request.
    /// Always false in v1, which runs every action during the request.
    #[serde(default, skip_serializing_if = "is_false")]
    pub queued: bool,
    /// The keyboard shortcuts that run the action, such as `mod+s`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_bindings: Vec<KeyBinding>,
}

/// The side of the page that a slide-over enters from: its start, the left in a left-to-right
/// language, or its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum SlideOverPosition {
    /// The start of the page.
    Start,
    /// The end of the page.
    End,
}

/// What an action's modal shows of one record, which the page loads as its `actionModal` prop when
/// the modal opens, under the run's authorization.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ActionModal {
    /// The input that the modal's fields start from, by field, in place of their defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<Map<String, Value>>,
    /// The labels of the related records that the fill's relationship selects choose, by field.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub option_labels: Map<String, Value>,
    /// The heading, in place of the action's `modalHeading`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// The description, in place of the action's `modalDescription`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The states of the entries of the action's `modalContent`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<EntryStates>,
}

/// The name of one of Halogen's built-in actions, which the renderer shows in the panel's own words.
/// `EditAction` and `ViewAction` lead to a record's pages, `DeleteAction` deletes a record, and
/// `DeleteBulkAction`, named `delete` among the bulk actions, deletes the selected records. A
/// relation manager's table also creates a related record (`CreateAction`), links one
/// (`AttachAction`, `AssociateAction`) and unlinks one (`DetachAction`, `DissociateAction`). A
/// resource's list downloads its records (`export`) and writes them from a file (`import`). Any
/// other action's name is the host's, which the renderer can't know, and which can't be one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum BuiltinActionName {
    /// Opens a record's edit page.
    Edit,
    /// Opens a record's View page.
    View,
    /// Deletes a record, or among the bulk actions the selected records.
    Delete,
    /// Creates a related record from a relation manager's table.
    Create,
    /// Links an existing record to the owner, in a relation manager's many-to-many table.
    Attach,
    /// Unlinks a record from the owner, in a relation manager's many-to-many table.
    Detach,
    /// Links an existing record to the owner, in a relation manager's one-to-many table.
    Associate,
    /// Unlinks a record from the owner, in a relation manager's one-to-many table.
    Dissociate,
    /// Downloads the records that the list's search, filters, tab and sort select.
    Export,
    /// Writes records from a CSV file, through the import's dialog.
    Import,
}

impl BuiltinActionName {
    /// Every built-in action.
    pub const ALL: [Self; 10] = [
        Self::Edit,
        Self::View,
        Self::Delete,
        Self::Create,
        Self::Attach,
        Self::Detach,
        Self::Associate,
        Self::Dissociate,
        Self::Export,
        Self::Import,
    ];

    /// The action's name, as the schema writes it.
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
            Self::Export => "export",
            Self::Import => "import",
        }
    }
}

/// How an action's trigger shows, as Filament's `button()`, `link()` and `iconButton()` set it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ActionView {
    /// A button with the label, and the icon before it.
    Button,
    /// A link with the label, and the icon before it.
    Link,
    /// The icon alone, named by the label, which is also its tooltip unless another is set.
    IconButton,
}

/// Actions shown together in one dropdown menu, whose trigger is an icon button, or for bulk
/// actions a button, unless `view` sets another.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ActionGroup {
    /// The actions in the menu, in order.
    pub group: Vec<Action>,
    /// The trigger's label, which defaults to "Open actions", or for bulk actions "Bulk actions".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The trigger's icon, which defaults to an ellipsis on an icon button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The trigger's color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// How the trigger shows, when not as an icon button, or for bulk actions a button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<ActionView>,
    /// The trigger's tooltip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
}

/// An entry of a list of actions: an action, or a group of them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(untagged)]
pub enum ActionItem {
    /// An action of its own.
    Action(Box<Action>),
    /// A group of actions, in one menu.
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
    use crate::Key;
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
            modal_width: Some(Width::TwoExtraLarge),
            slide_over: true,
            in_modal: true,
            is_resource_action: true,
            deselect_records_after_completion: true,
            queued: true,
            key_bindings: vec![KeyBinding::primary(Key::P)],
            ..publish()
        }));
        assert_eq!(action["icon"], json!("send"));
        assert_eq!(action["schema"], json!([]));
        assert_eq!(action["shouldOpenUrlInNewTab"], json!(true));
        assert_eq!(action["shouldMarkAsRead"], json!(true));
        assert_eq!(action["shouldMarkAsUnread"], json!(true));
        assert_eq!(action["modalSubmitActionLabel"], json!("Publish"));
        assert_eq!(action["isResourceAction"], json!(true));
        assert_eq!(action["modalIcon"], json!("send"));
        assert_eq!(action["modalWidth"], json!("2xl"));
        assert_eq!(action["slideOver"], json!(true));
        assert_eq!(action["inModal"], json!(true));
        assert_eq!(action["deselectRecordsAfterCompletion"], json!(true));
        assert_eq!(action["queued"], json!(true));
        assert_eq!(action["keyBindings"], json!(["mod+p"]));
    }

    #[test]
    fn an_action_carries_how_its_modal_shows_and_what_it_loads() {
        let action = round_trip(ActionItem::from(Action {
            modal_icon_color: Some(Color::Warning),
            modal_alignment: Some(Alignment::Center),
            sticky_modal_header: true,
            sticky_modal_footer: true,
            without_closing_by_clicking_away: true,
            slide_over_position: Some(SlideOverPosition::Start),
            modal_content: Some(Infolist::default()),
            has_record_modal: true,
            extra_footer_actions: vec![publish()],
            ..publish()
        }));
        assert_eq!(action["modalIconColor"], json!("warning"));
        assert_eq!(action["modalAlignment"], json!("center"));
        assert_eq!(action["stickyModalHeader"], json!(true));
        assert_eq!(action["stickyModalFooter"], json!(true));
        assert_eq!(action["withoutClosingByClickingAway"], json!(true));
        assert_eq!(action["slideOverPosition"], json!("start"));
        assert_eq!(action["modalContent"], json!({ "columns": {}, "components": [] }));
        assert_eq!(action["hasRecordModal"], json!(true));
        assert_eq!(action["extraFooterActions"][0]["name"], json!("publish"));
    }

    #[test]
    fn a_record_modal_leaves_out_what_it_does_not_set() {
        assert_eq!(round_trip(ActionModal::default()), json!({}));
        let modal = round_trip(ActionModal {
            fill: Some(Map::from_iter([("user_id".to_owned(), json!(3))])),
            option_labels: Map::from_iter([("user_id".to_owned(), json!("Ada"))]),
            heading: Some("Approve Ada's comment?".into()),
            description: Some("Readers see it at once.".into()),
            content: Some(EntryStates::default()),
        });
        assert_eq!(
            modal,
            json!({
                "fill": { "user_id": 3 },
                "optionLabels": { "user_id": "Ada" },
                "heading": "Approve Ada's comment?",
                "description": "Readers see it at once.",
                "content": { "values": {}, "urls": {} },
            })
        );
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
