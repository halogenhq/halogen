use crate::form::{Form, FormComponent, IntoComponents};
use crate::schema;
use crate::{Color, Icon};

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
///     .visible(|post: &Post| !post.published)
/// ```
pub struct ActionDefinition<M, I = ()> {
    label: Option<String>,
    icon: Option<Icon>,
    color: Option<Color>,
    requires_confirmation: bool,
    pub(super) form: Option<Form<I>>,
    pub(super) visible: Option<Box<RecordFn<M>>>,
    pub(super) disabled: Option<Box<RecordFn<M>>>,
    pub(super) authorization_tooltip: bool,
}

impl<M, I: 'static> ActionDefinition<M, I> {
    /// The definition that an action's `definition` builds on.
    pub(super) fn new() -> Self {
        Self {
            label: None,
            icon: None,
            color: None,
            requires_confirmation: false,
            form: None,
            visible: None,
            disabled: None,
            authorization_tooltip: false,
        }
    }

    /// The action's label, which defaults to its name as a sentence: "Publish selected" for
    /// `PublishSelected`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Asks the user to confirm before the action runs.
    pub fn requires_confirmation(mut self) -> Self {
        self.requires_confirmation = true;
        self
    }

    /// The fields of the modal that collects the action's input before it runs, bound to the
    /// input's typed keys, as in `TextInput::new(PublishInput::note)`. Pass a tuple to mix field
    /// types. The input is validated by the fields' rules, as a create form's.
    pub fn schema<K>(mut self, components: impl IntoComponents<dyn FormComponent<I>, K>) -> Self {
        self.form = Some(Form::new().components(components));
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

    /// The action's schema, named `name`.
    pub(super) fn to_schema(&self, name: &str) -> schema::Action {
        schema::Action {
            name: name.to_owned(),
            label: self.label.clone().unwrap_or_else(|| default_label(name)),
            icon: self.icon,
            color: self.color,
            requires_confirmation: self.requires_confirmation,
            schema: self.form.as_ref().map(|form| form.to_schema().components),
            ..schema::Action::default()
        }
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
}
