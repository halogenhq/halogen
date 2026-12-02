use super::ActionDefinition;
use crate::Icon;
use crate::schema::{self, ModalWidth};

/// The modal that an action opens before it runs, when it asks for confirmation or has fields.
#[derive(Default)]
pub(super) struct Modal {
    heading: Option<String>,
    description: Option<String>,
    submit_action_label: Option<String>,
    icon: Option<Icon>,
    width: Option<ModalWidth>,
    slide_over: bool,
}

impl Modal {
    /// Sets the modal's keys of the action's schema.
    pub(super) fn apply(&self, action: &mut schema::Action) {
        action.modal_heading = self.heading.clone();
        action.modal_description = self.description.clone();
        action.modal_submit_action_label = self.submit_action_label.clone();
        action.modal_icon = self.icon;
        action.modal_width = self.width;
        action.slide_over = self.slide_over;
    }
}

impl<M, I: 'static> ActionDefinition<M, I> {
    /// The modal's heading, which defaults to the action's label.
    pub fn modal_heading(mut self, heading: impl Into<String>) -> Self {
        self.modal.heading = Some(heading.into());
        self
    }

    /// The text under the modal's heading. A confirmation asks whether to go on unless this says
    /// otherwise.
    pub fn modal_description(mut self, description: impl Into<String>) -> Self {
        self.modal.description = Some(description.into());
        self
    }

    /// The label of the modal's button that runs the action, which defaults to "Confirm" for a
    /// confirmation and to "Submit" otherwise.
    pub fn modal_submit_action_label(mut self, label: impl Into<String>) -> Self {
        self.modal.submit_action_label = Some(label.into());
        self
    }

    /// The icon beside the modal's heading, which a confirmation defaults to a warning sign.
    pub fn modal_icon(mut self, icon: Icon) -> Self {
        self.modal.icon = Some(icon);
        self
    }

    /// How wide the modal is at most, which defaults to [`ModalWidth::Medium`] for a confirmation or
    /// a slide-over, and to [`ModalWidth::TwoExtraLarge`] for a modal with fields.
    pub fn modal_width(mut self, width: ModalWidth) -> Self {
        self.modal.width = Some(width);
        self
    }

    /// Opens the modal as a panel that slides over from the side of the page, which leaves room for
    /// a long form.
    pub fn slide_over(mut self) -> Self {
        self.modal.slide_over = true;
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_modal_carries_its_heading_description_button_icon_and_width() {
        let definition = ActionDefinition::<(), ()>::new()
            .requires_confirmation()
            .modal_heading("Publish the post?")
            .modal_description("Readers see it at once.")
            .modal_submit_action_label("Publish")
            .modal_icon(Icon::Send)
            .modal_width(ModalWidth::Large)
            .slide_over();
        let schema = serde_json::to_value(definition.to_schema("publish")).unwrap();
        assert_eq!(schema["modalHeading"], json!("Publish the post?"));
        assert_eq!(schema["modalDescription"], json!("Readers see it at once."));
        assert_eq!(schema["modalSubmitActionLabel"], json!("Publish"));
        assert_eq!(schema["modalIcon"], json!("send"));
        assert_eq!(schema["modalWidth"], json!("lg"));
        assert_eq!(schema["slideOver"], json!(true));
    }

    #[test]
    fn the_renderer_picks_the_modal_defaults() {
        let schema = serde_json::to_value(ActionDefinition::<(), ()>::new().to_schema("publish")).unwrap();
        for key in [
            "modalHeading",
            "modalDescription",
            "modalSubmitActionLabel",
            "modalIcon",
            "modalWidth",
            "slideOver",
        ] {
            assert!(schema.get(key).is_none(), "{key}");
        }
    }
}
