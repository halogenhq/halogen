use laravel::rate_limit::Limit;

use super::modal::Modal;
use super::trigger::{Trigger, trigger_methods};
use super::url::UrlFn;
use crate::form::{Form, FormComponent, IntoComponents};
use crate::schema::{self, KeyBinding};

/// A closure that decides something about a record, such as whether it shows the action.
pub(super) type RecordFn<M> = dyn Fn(&M) -> bool + Send + Sync;

/// How an action shows, and on which records of the model `M`. `I` is the action's input, whose
/// fields [`schema`](Self::schema) lays out in the action's modal.
///
/// ```ignore
/// definition
///     .label("Publish")
///     .icon(Icon::Send)
///     .requires_confirmation()
///     .modal_description("Readers see the post at once.")
///     .visible(|post: &Post| !post.published)
/// ```
pub struct ActionDefinition<M, I = ()> {
    trigger: Trigger,
    requires_confirmation: bool,
    pub(super) modal: Modal,
    pub(super) form: Option<Form<I>>,
    pub(super) visible: Option<Box<RecordFn<M>>>,
    pub(super) disabled: Option<Box<RecordFn<M>>>,
    pub(super) authorization_tooltip: bool,
    deselect_records_after_completion: bool,
    pub(super) in_modal: bool,
    pub(super) rate_limit: Option<Limit>,
    /// The page that a built-in action, such as `EditAction`, opens for a record instead of running.
    pub(super) url: Option<Box<UrlFn<M>>>,
    pub(super) key_bindings: Vec<KeyBinding>,
}

impl<M, I: 'static> ActionDefinition<M, I> {
    /// The definition that an action's `definition` builds on.
    pub(super) fn new() -> Self {
        Self {
            trigger: Trigger::default(),
            requires_confirmation: false,
            modal: Modal::default(),
            form: None,
            visible: None,
            disabled: None,
            authorization_tooltip: false,
            deselect_records_after_completion: false,
            in_modal: false,
            rate_limit: None,
            url: None,
            key_bindings: Vec::new(),
        }
    }

    trigger_methods!();

    /// Asks the user to confirm before the action runs.
    pub fn requires_confirmation(mut self) -> Self {
        self.requires_confirmation = true;
        self
    }

    /// Adds fields to the modal that collects the action's input before it runs, bound to the
    /// input's typed keys, as in `TextInput::new(PublishInput::note)`. Pass a tuple of up to 32 to
    /// mix field types. The input is validated by the fields' rules, as a create form's.
    ///
    /// A relationship select, such as `Select::relationship(ChangeAuthorInput::user_id, User::name)`,
    /// chooses among the records that the resource's form offers on the column of the same name and
    /// title, so that the related resource's query scope and policy bound both alike. The panel
    /// fails to boot when the form has no such select.
    pub fn schema(mut self, components: impl IntoComponents<dyn FormComponent<I>>) -> Self {
        self.form = Some(self.form.take().unwrap_or_default().components(components));
        self
    }

    /// Shows the action only on the records for which `visible` is true. A request that runs it on
    /// another record is a `403`.
    pub fn visible(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.visible = Some(Box::new(visible));
        self
    }

    /// Disables the action on the records for which `disabled` is true. A request that runs it on
    /// one is a `403`.
    pub fn disabled(mut self, disabled: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.disabled = Some(Box::new(disabled));
        self
    }

    /// Shows the action disabled, with the message of `authorize`'s denial as its tooltip, on the
    /// records that the user may not run it on, instead of hiding it there.
    pub fn authorization_tooltip(mut self) -> Self {
        self.authorization_tooltip = true;
        self
    }

    /// Clears the table's selection once the bulk action has run, as a bulk delete does. The
    /// selection stays by default, so that another bulk action can run on the same records.
    pub fn deselect_records_after_completion(mut self) -> Self {
        self.deselect_records_after_completion = true;
        self
    }

    /// Shows the record's View page in a modal over the current page instead of going to it, for the
    /// built-in `ViewAction`: `actions.add_with::<ViewAction>(|definition| definition.in_modal())`.
    pub fn in_modal(mut self) -> Self {
        self.in_modal = true;
        self
    }

    /// Lets each user run the action `attempts` times a minute, on each record for a record action,
    /// counted by the framework's rate limiter in the default cache store. A run over the limit is a
    /// `429`, with a toast that tells when to try again, and the action doesn't run.
    ///
    /// # Panics
    ///
    /// When `attempts` is zero.
    #[track_caller]
    pub fn rate_limit(mut self, attempts: u32) -> Self {
        self.rate_limit = Some(Limit::per_minute(attempts));
        self
    }

    /// Opens `url`'s page for a record instead of running the action, as the built-in `EditAction`
    /// opens the edit page. A request that runs the action anyway still runs its `handle`.
    pub(super) fn url(mut self, url: impl Fn(&M) -> Option<String> + Send + Sync + 'static) -> Self {
        self.url = Some(Box::new(url));
        self
    }

    /// The action's schema, named `name`.
    pub(super) fn to_schema(&self, name: &str) -> schema::Action {
        let mut action = schema::Action {
            name: name.to_owned(),
            label: self
                .trigger
                .label
                .as_ref()
                .map_or_else(|| default_label(name), crate::i18n::Label::text),
            icon: self.trigger.icon,
            color: self.trigger.color,
            view: self.trigger.view,
            tooltip: self.trigger.tooltip.clone(),
            requires_confirmation: self.requires_confirmation,
            schema: self.form.as_ref().map(|form| form.to_schema().components),
            deselect_records_after_completion: self.deselect_records_after_completion,
            in_modal: self.in_modal,
            key_bindings: self.key_bindings.clone(),
            ..schema::Action::default()
        };
        self.modal.apply(&mut action);
        action
    }
}

/// A kebab-case name as a sentence, as Filament labels an action by its name: `publish-selected`
/// is "Publish selected".
fn default_label(name: &str) -> String {
    let words = name.replace('-', " ");
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Color, Icon};

    #[test]
    fn the_label_defaults_to_the_name_as_a_sentence() {
        assert_eq!(default_label("publish"), "Publish");
        assert_eq!(default_label("publish-selected"), "Publish selected");
        assert_eq!(default_label(""), "");
    }

    #[test]
    fn an_action_carries_its_label_icon_color_and_confirmation() {
        let definition = ActionDefinition::<(), ()>::new()
            .label("Send it")
            .icon(Icon::Send)
            .color(Color::Success)
            .requires_confirmation();
        assert_eq!(
            serde_json::to_value(definition.to_schema("publish")).unwrap(),
            json!({
                "name": "publish",
                "label": "Send it",
                "icon": "send",
                "color": "success",
                "requiresConfirmation": true,
            })
        );
    }

    #[test]
    #[should_panic(expected = "a rate limit must allow at least one attempt")]
    fn a_rate_limit_allows_an_attempt() {
        let _ = ActionDefinition::<(), ()>::new().rate_limit(0);
    }

    #[test]
    fn an_action_shows_as_a_button_a_link_or_an_icon() {
        let view = |definition: ActionDefinition<()>| serde_json::to_value(definition.to_schema("publish")).unwrap();
        assert_eq!(view(ActionDefinition::new().button())["view"], json!("button"));
        assert_eq!(view(ActionDefinition::new().link())["view"], json!("link"));
        let icon = view(
            ActionDefinition::new()
                .icon(Icon::Send)
                .icon_button()
                .tooltip("Publish now"),
        );
        assert_eq!(icon["view"], json!("iconButton"));
        assert_eq!(icon["label"], json!("Publish"));
        assert_eq!(icon["tooltip"], json!("Publish now"));
    }
}
