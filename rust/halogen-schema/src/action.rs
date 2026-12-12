use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::components::is_false;
use crate::{
    Alignment, Color, Component, ContainerSize, EntryStates, Icon, Infolist, KeyBinding, NavigationBadge, Width,
};

/// An action a user can run, on a record, on the selected records or on a page. `name` is its wire
/// ID, which the server derives from the action's type, such as `publish-selected` for
/// `PublishSelected`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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
    /// Whether a button shows its color as an outline on the card, rather than filled.
    #[serde(default, skip_serializing_if = "is_false")]
    pub outlined: bool,
    /// The trigger's size, which defaults to `sm`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<ActionSize>,
    /// Where the trigger's icon sits beside its label, which defaults to before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_position: Option<IconPosition>,
    /// The size of its container from which the trigger shows its label: below it, it is an icon
    /// button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labeled_from: Option<ContainerSize>,
    /// The badge on the trigger's corner, such as a count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<NavigationBadge>,
    /// Whether the action asks the user to confirm before it runs.
    pub requires_confirmation: bool,
    /// Whether a run needs the user's password, or their second factor, confirmed within the panel's
    /// timeout: a run without it leads to the confirm page first.
    #[serde(default, skip_serializing_if = "is_false")]
    pub requires_password_confirmation: bool,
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
    /// The endpoint that a notification's action posts to, which runs a record action there under its
    /// authorization and rate limit, instead of opening a URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_url: Option<String>,
    /// Whether a notification's action closes the toast once the user picks it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub should_close: bool,
    /// The modal's heading, which defaults to the action's label, followed by the record's title for a
    /// record action, as `Publish “Hello”`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_heading: Option<String>,
    /// The text under the heading, which has none unless set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_description: Option<String>,
    /// The label of the button that runs the action, which defaults to the action's label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_submit_action_label: Option<String>,
    /// The icon beside the heading. A danger action's defaults to a warning sign, and any other has
    /// none unless set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal_icon: Option<Icon>,
    /// How wide the modal is at most, set on every action that opens one: unless the action sets
    /// another, `md` for a confirmation or a slide-over and `2xl` for a modal with fields, content or
    /// footer actions (see [`Action::default_modal_width`]).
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
    /// The field of a record action's input that receives the route keys of the table's selected
    /// records when the action runs on a row, as "Copy category to selected" reads them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_records_field: Option<String>,
    /// Whether the action runs on the queue rather than during the request: its run answers at once,
    /// and the shared `queuedRuns` prop reports its progress until a notification sums it up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub queued: bool,
    /// The keyboard shortcuts that run the action, in one string, each apart by a space, as UI SDK
    /// takes them: `mod+s`, or `p mod+shift+p`.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        with = "crate::components::key_binding::spaced"
    )]
    pub key_bindings: Vec<KeyBinding>,
    /// Whether a run carries the version of the record as the page or the row showed it, which the
    /// server compares with the record's current one before the action runs: a record action's in
    /// its state's `version`, a bulk action's per selected row in the list's `recordVersions`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub requires_version: bool,
    /// The values that each row the action runs on shows at once, by column name, until the server
    /// answers: what the action writes, the same on every record, for a bulk action's selected rows
    /// and a record action's row alike. A record action whose state has its own `optimistic` shows
    /// that instead. A refused run puts the rows back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optimistic: Option<Map<String, Value>>,
}

impl Action {
    /// How wide the action's modal is unless the action sets a width: `md` for a confirmation or a
    /// slide-over, `2xl` for a dialog with fields, content or footer actions, and `None` for an
    /// action that opens no modal.
    pub fn default_modal_width(&self) -> Option<Width> {
        let has_form = self.schema.as_ref().is_some_and(|schema| !schema.is_empty())
            || self.modal_content.is_some()
            || !self.extra_footer_actions.is_empty();
        if self.slide_over || (self.requires_confirmation && !has_form) {
            Some(Width::Medium)
        } else if has_form {
            Some(Width::TwoExtraLarge)
        } else {
            None
        }
    }
}

/// The side of the page that a slide-over enters from: its start, the left in a left-to-right
/// language, or its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
    /// What each of the action's `extraFooterActions` is on the record for the user, by name: the
    /// modal hides a footer action without a state, shows a disabled one with its tooltip, and toasts a
    /// denied one's `authorizationNotification` when it is chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footer_actions: Option<BTreeMap<String, RecordActionState>>,
}

/// The name of one of Halogen's built-in actions, which the renderer shows in the panel's own words.
/// `EditAction` and `ViewAction` lead to a record's pages, `DeleteAction` deletes a record, and
/// `DeleteBulkAction`, named `delete` among the bulk actions, deletes the selected records. A
/// relation manager's table also creates a related record (`CreateAction`), links one
/// (`AttachAction`, `AssociateAction`) and unlinks one (`DetachAction`, `DissociateAction`). A
/// resource's list downloads its records (`export`) and writes them from a file (`import`). A
/// resource that soft-deletes its records restores them (`RestoreAction`, `RestoreBulkAction`) and
/// deletes them for good (`ForceDeleteAction`, `ForceDeleteBulkAction`). Any
/// other action's name is the host's, which the renderer can't know, and which can't be one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
    /// Takes a record out of the trash of a resource that soft-deletes its records, or among the bulk
    /// actions the selected records.
    Restore,
    /// Deletes a record in the trash for good, or among the bulk actions the selected records. Its name
    /// is in kebab case, as every action's that a type names.
    #[serde(rename = "force-delete")]
    ForceDelete,
}

impl BuiltinActionName {
    /// Every built-in action.
    pub const ALL: [Self; 12] = [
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
        Self::Restore,
        Self::ForceDelete,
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
            Self::Restore => "restore",
            Self::ForceDelete => "force-delete",
        }
    }
}

/// How an action's trigger shows, as Filament's `button()`, `link()`, `iconButton()` and `badge()`
/// set it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ActionView {
    /// A button with the label, and the icon before it.
    Button,
    /// A link with the label, and the icon before it.
    Link,
    /// The icon alone, named by the label, which is also its tooltip unless another is set.
    IconButton,
    /// A badge with the label, in the subtle tint of its color.
    Badge,
}

/// The size of an action's trigger, as Filament's `Size` sets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionSize {
    /// Smaller than a table row's controls.
    #[serde(rename = "xs")]
    ExtraSmall,
    /// A table row's or a toolbar's control.
    #[serde(rename = "sm")]
    Small,
    /// A form's control.
    #[serde(rename = "md")]
    Medium,
    /// Larger than a form's control.
    #[serde(rename = "lg")]
    Large,
}

/// Where an icon sits beside its label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IconPosition {
    /// Before the label.
    Before,
    /// After the label.
    After,
}

/// Where a dropdown menu opens beside its trigger: on a side, and aligned with the trigger's start,
/// center or end, as in `bottom-end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DropdownPlacement {
    /// Above the trigger, centered.
    Top,
    /// Above the trigger, from its start.
    TopStart,
    /// Above the trigger, up to its end.
    TopEnd,
    /// Below the trigger, centered.
    Bottom,
    /// Below the trigger, from its start.
    BottomStart,
    /// Below the trigger, up to its end.
    BottomEnd,
    /// Left of the trigger, centered.
    Left,
    /// Left of the trigger, from its top.
    LeftStart,
    /// Left of the trigger, up to its bottom.
    LeftEnd,
    /// Right of the trigger, centered.
    Right,
    /// Right of the trigger, from its top.
    RightStart,
    /// Right of the trigger, up to its bottom.
    RightEnd,
}

/// Actions shown together in one dropdown menu, whose trigger is an icon button, or for bulk
/// actions a button, unless `view` sets another. A group in the group is a section of the menu, set
/// apart from the others by a divider. With `buttonGroup`, the actions show as one row of joined
/// buttons instead of a menu.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionGroup {
    /// The actions in the menu, and its sections, in order.
    pub group: Vec<ActionItem>,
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
    /// Whether a button trigger shows its color as an outline on the card, rather than filled.
    #[serde(default, skip_serializing_if = "is_false")]
    pub outlined: bool,
    /// The trigger's size, which defaults to `sm`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<ActionSize>,
    /// Where the trigger's icon sits beside its label, which defaults to before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_position: Option<IconPosition>,
    /// The size of its container from which the trigger shows its label: below it, it is an icon
    /// button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labeled_from: Option<ContainerSize>,
    /// The badge on the trigger's corner, such as a count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<NavigationBadge>,
    /// Where the menu opens beside its trigger, which defaults to below it, up to its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropdown_placement: Option<DropdownPlacement>,
    /// How wide the menu is, which defaults to its longest label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropdown_width: Option<Width>,
    /// How tall the menu grows, in pixels, before it scrolls, which defaults to the room that the
    /// page leaves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<u32>,
    /// Whether the actions show as one row of joined buttons, rather than in a menu.
    #[serde(default, skip_serializing_if = "is_false")]
    pub button_group: bool,
}

/// An entry of a list of actions: an action, or a group of them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

impl ActionItem {
    /// The entry's actions, in order: itself, or each action of the group and of its sections.
    pub fn actions(&self) -> Vec<&Action> {
        match self {
            Self::Action(action) => vec![action],
            Self::Group(group) => group.group.iter().flat_map(Self::actions).collect(),
        }
    }

    /// The entry's actions, in order, to change, as [`actions`](Self::actions) lists them.
    pub fn actions_mut(&mut self) -> Vec<&mut Action> {
        match self {
            Self::Action(action) => vec![action],
            Self::Group(group) => group.group.iter_mut().flat_map(Self::actions_mut).collect(),
        }
    }
}

/// What an action is on one record, which the page receives per record beside the schema. A record
/// that hides an action has no state for it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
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
    /// The trigger's label on the record, in place of the action's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The trigger's icon on the record, in place of the action's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The trigger's color on the record, in place of the action's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// The badge on the trigger's corner on the record, in place of the action's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<NavigationBadge>,
    /// The policy's denial, which the trigger shows as a danger toast instead of running the
    /// action, for an action that the user may not run on the record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_notification: Option<String>,
    /// The record's version as the page or the row shows it, which the run of an action that
    /// requires one sends back as `?version=`: an integer, or text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Value>,
    /// The values that the record's row shows at once, by column name, as the action runs, until the
    /// server answers: what the action writes, for an optimistic action. A refused run puts the row
    /// back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optimistic: Option<Map<String, Value>>,
}

/// How a bulk action's run went on each selected record, which the page receives in the run's
/// flash as `bulkOutcome`, each selected route key once, in the order of the selection.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkOutcome {
    /// The outcome of each selected record.
    pub records: Vec<RecordOutcome>,
}

/// How a bulk action's run went on one selected record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordOutcome {
    /// The record's route key, as the selection sent it.
    pub key: String,
    /// The record's title, when the run found the record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What the run did with the record.
    pub outcome: Outcome,
    /// Why the run rejected the record, failed on it or didn't attempt it, when it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// What a bulk action's run did with one selected record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    /// The action ran on the record, and its writes stay.
    Succeeded,
    /// The action didn't run on the record: it isn't in the user's reach, the action's `authorize`,
    /// `visible` or `disabled` refused it, it changed since the user selected it, or the action
    /// skipped it.
    Rejected,
    /// The action failed on the record, whose writes rolled back.
    Failed,
    /// The run stopped before the record, or rolled the record's writes back with the rest of an
    /// atomic run.
    NotAttempted,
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
            selected_records_field: Some("posts".into()),
            queued: true,
            key_bindings: vec![KeyBinding::new(Key::P), KeyBinding::primary(Key::P).shift()],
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
        assert_eq!(action["selectedRecordsField"], json!("posts"));
        assert_eq!(action["queued"], json!(true));
        assert_eq!(action["keyBindings"], json!("p mod+shift+p"));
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
            footer_actions: Some(BTreeMap::from_iter([(
                "schedule-post".to_owned(),
                RecordActionState::default(),
            )])),
        });
        assert_eq!(
            modal,
            json!({
                "fill": { "user_id": 3 },
                "optionLabels": { "user_id": "Ada" },
                "heading": "Approve Ada's comment?",
                "description": "Readers see it at once.",
                "content": { "values": {}, "urls": {} },
                "footerActions": { "schedule-post": {} },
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
    fn a_group_holds_its_actions_and_sections() {
        let group = round_trip(ActionItem::Group(ActionGroup {
            group: vec![publish().into()],
            ..ActionGroup::default()
        }));
        assert_eq!(group, json!({ "group": [round_trip(ActionItem::from(publish()))] }));

        let section = ActionGroup {
            group: vec![
                Action {
                    name: "delete".into(),
                    ..publish()
                }
                .into(),
            ],
            ..ActionGroup::default()
        };
        let mut nested = ActionItem::Group(ActionGroup {
            group: vec![publish().into(), ActionItem::Group(section)],
            label: Some("More".into()),
            icon: Some(Icon::Send),
            view: Some(ActionView::Button),
            outlined: true,
            dropdown_placement: Some(DropdownPlacement::TopStart),
            dropdown_width: Some(Width::Small),
            max_height: Some(320),
            button_group: true,
            ..ActionGroup::default()
        });
        let names = |item: &ActionItem| {
            item.actions()
                .iter()
                .map(|action| action.name.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&nested), ["publish", "delete"]);
        nested.actions_mut()[1].label = "Delete".into();

        let json = round_trip(nested);
        assert_eq!(json["label"], json!("More"));
        assert_eq!(json["view"], json!("button"));
        assert_eq!(json["outlined"], json!(true));
        assert_eq!(json["dropdownPlacement"], json!("top-start"));
        assert_eq!(json["dropdownWidth"], json!("sm"));
        assert_eq!(json["maxHeight"], json!(320));
        assert_eq!(json["buttonGroup"], json!(true));
        assert_eq!(json["group"][1]["group"][0]["label"], json!("Delete"));
    }

    #[test]
    fn a_trigger_carries_its_style_size_icon_position_and_badge() {
        let action = round_trip(ActionItem::from(Action {
            view: Some(ActionView::Badge),
            color: Some(Color::Warning),
            outlined: true,
            size: Some(ActionSize::Large),
            icon_position: Some(IconPosition::After),
            labeled_from: Some(ContainerSize::Md),
            badge: Some(NavigationBadge {
                label: "3".into(),
                color: Some(Color::Warning),
                tooltip: None,
            }),
            ..publish()
        }));
        assert_eq!(action["view"], json!("badge"));
        assert_eq!(action["outlined"], json!(true));
        assert_eq!(action["size"], json!("lg"));
        assert_eq!(action["iconPosition"], json!("after"));
        assert_eq!(action["labeledFrom"], json!("md"));
        assert_eq!(action["badge"], json!({ "label": "3", "color": "warning" }));
    }

    #[test]
    fn a_record_state_leaves_out_what_it_does_not_set() {
        assert_eq!(round_trip(RecordActionState::default()), json!({}));
        let state = RecordActionState {
            disabled: true,
            tooltip: Some("Not yours.".into()),
            url: Some("/blog/hello".into()),
            ..RecordActionState::default()
        };
        assert_eq!(
            round_trip(state),
            json!({ "disabled": true, "tooltip": "Not yours.", "url": "/blog/hello" })
        );
        let state = RecordActionState {
            label: Some("Unfeature".into()),
            icon: Some(Icon::PinOff),
            color: Some(Color::Gray),
            badge: Some(NavigationBadge {
                label: "2".into(),
                ..NavigationBadge::default()
            }),
            authorization_notification: Some("An editor features posts.".into()),
            ..RecordActionState::default()
        };
        assert_eq!(
            round_trip(state),
            json!({
                "label": "Unfeature",
                "icon": "pin-off",
                "color": "gray",
                "badge": { "label": "2" },
                "authorizationNotification": "An editor features posts.",
            })
        );
    }

    #[test]
    fn a_state_carries_the_version_that_a_run_sends_back() {
        let state = RecordActionState {
            version: Some(json!("2026-12-01 09:30:00")),
            ..RecordActionState::default()
        };
        assert_eq!(round_trip(state), json!({ "version": "2026-12-01 09:30:00" }));
        let action = round_trip(ActionItem::from(Action {
            requires_version: true,
            ..publish()
        }));
        assert_eq!(action["requiresVersion"], json!(true));
    }

    #[test]
    fn a_bulk_outcome_lists_each_selected_record_once() {
        let outcome = BulkOutcome {
            records: vec![
                RecordOutcome {
                    key: "1".into(),
                    title: Some("Ready".into()),
                    outcome: Outcome::Succeeded,
                    reason: None,
                },
                RecordOutcome {
                    key: "2".into(),
                    title: None,
                    outcome: Outcome::NotAttempted,
                    reason: Some("The feed is down".into()),
                },
            ],
        };
        assert_eq!(
            round_trip(outcome),
            json!({ "records": [
                { "key": "1", "title": "Ready", "outcome": "succeeded" },
                { "key": "2", "outcome": "notAttempted", "reason": "The feed is down" },
            ] })
        );
    }
}
