use serde_json::{Map, Value};

use super::ActionDefinition;
use crate::entries::Infolist;
use crate::i18n::Label;
use crate::schema::{self, Alignment, SlideOverPosition};
use crate::{Color, Icon, Width};

/// A closure that words the modal for a record, such as its heading.
type TextFn<M> = dyn Fn(&M) -> String + Send + Sync;

/// The modal that an action opens before it runs, when it asks for confirmation, has fields or
/// shows content, as every record shows it.
#[derive(Default)]
pub(super) struct Modal {
    pub(super) heading: Option<Label>,
    pub(super) description: Option<Label>,
    pub(super) submit_action_label: Option<Label>,
    icon: Option<Icon>,
    icon_color: Option<Color>,
    width: Option<Width>,
    alignment: Option<Alignment>,
    sticky_header: bool,
    sticky_footer: bool,
    without_closing_by_clicking_away: bool,
    slide_over: bool,
    slide_over_position: Option<SlideOverPosition>,
}

impl Modal {
    /// The width that the definition sets, before the schema's default for what the modal shows.
    pub(super) fn width(&self) -> Option<Width> {
        self.width
    }

    /// Sets the modal's keys of the action's schema.
    pub(super) fn apply(&self, action: &mut schema::Action) {
        action.modal_heading = self.heading.as_ref().map(Label::text);
        action.modal_description = self.description.as_ref().map(Label::text);
        action.modal_submit_action_label = self.submit_action_label.as_ref().map(Label::text);
        action.modal_icon = self.icon;
        action.modal_icon_color = self.icon_color;
        action.modal_width = self.width;
        action.modal_alignment = self.alignment;
        action.sticky_modal_header = self.sticky_header;
        action.sticky_modal_footer = self.sticky_footer;
        action.without_closing_by_clicking_away = self.without_closing_by_clicking_away;
        action.slide_over = self.slide_over;
        action.slide_over_position = self.slide_over_position;
    }
}

/// What the modal shows of the record it opens for, which the page loads when it opens.
pub(super) struct RecordModal<M> {
    heading: Option<Box<TextFn<M>>>,
    description: Option<Box<TextFn<M>>>,
    content: Option<Infolist<M>>,
}

impl<M: 'static> RecordModal<M> {
    /// Whether the modal shows anything of the record.
    pub(super) fn is_set(&self) -> bool {
        self.heading.is_some() || self.description.is_some() || self.content.is_some()
    }

    /// The schema of the content's entries.
    pub(super) fn content_schema(&self) -> Option<schema::Infolist> {
        self.content.as_ref().map(Infolist::to_schema)
    }

    /// The heading, description and content's entries that the modal shows `user` of `record`, whose
    /// `attributes` are the record as its model serializes it. An entry that its `visible_for` or
    /// `visible` hides sends no value.
    pub(super) async fn apply<U: Send + Sync + 'static>(
        &self,
        modal: &mut schema::ActionModal,
        user: &U,
        record: &M,
        attributes: &Map<String, Value>,
    ) -> laravel::Result<()> {
        modal.heading = self.heading.as_ref().map(|heading| heading(record));
        modal.description = self.description.as_ref().map(|description| description(record));
        modal.content = match &self.content {
            Some(content) => {
                let access = content.access_to(Some(user), record).await?;
                Some(content.entry_states(record, attributes, &access).await?)
            }
            None => None,
        };
        Ok(())
    }
}

impl<M> Default for RecordModal<M> {
    fn default() -> Self {
        Self {
            heading: None,
            description: None,
            content: None,
        }
    }
}

impl<M: 'static, I: 'static> ActionDefinition<M, I> {
    /// The modal's heading, which defaults to the action's label, followed by the record's title for a
    /// record action, as `Publish “Hello”`.
    pub fn modal_heading(mut self, heading: impl Into<Label>) -> Self {
        self.modal.heading = Some(heading.into());
        self
    }

    /// The modal's heading on each record, such as `|comment| format!("Approve {}'s comment?",
    /// comment.author_name)`, in place of [`modal_heading`](Self::modal_heading).
    pub fn modal_heading_with(mut self, heading: impl Fn(&M) -> String + Send + Sync + 'static) -> Self {
        self.record_modal.heading = Some(Box::new(heading));
        self
    }

    /// The text under the modal's heading, such as what the action changes. Unless this or
    /// [`modal_description_with`](Self::modal_description_with) sets it, a confirmation, which has no
    /// fields, content or footer actions, asks whether to go on, and any other modal has none.
    pub fn modal_description(mut self, description: impl Into<Label>) -> Self {
        self.modal.description = Some(description.into());
        self
    }

    /// The text under the modal's heading on each record, in place of
    /// [`modal_description`](Self::modal_description).
    pub fn modal_description_with(mut self, description: impl Fn(&M) -> String + Send + Sync + 'static) -> Self {
        self.record_modal.description = Some(Box::new(description));
        self
    }

    /// Shows `content`'s entries of the record in the modal, above its fields, read-only, as the
    /// View page shows its infolist: a comment to approve, or a post to hand over.
    ///
    /// # Panics
    ///
    /// When the infolist has a lazy section, which the modal shows at once, or a relationship entry,
    /// whose relation only a resource's own infolist names.
    pub fn content(mut self, content: Infolist<M>) -> Self {
        assert!(
            content.to_schema().lazy_sections().is_empty(),
            "an action's modal shows its content at once, so it has no lazy section",
        );
        self.record_modal.content = Some(content);
        self
    }

    /// The label of the modal's button that runs the action, which defaults to the action's label,
    /// so that the button says what it does.
    pub fn modal_submit_action_label(mut self, label: impl Into<Label>) -> Self {
        self.modal.submit_action_label = Some(label.into());
        self
    }

    /// The icon beside the modal's heading. A danger action's defaults to a warning sign, and any other has none
    /// unless set.
    pub fn modal_icon(mut self, icon: Icon) -> Self {
        self.modal.icon = Some(icon);
        self
    }

    /// The color of the icon beside the modal's heading, such as [`Color::Success`] for an approval,
    /// which defaults to the action's own.
    pub fn modal_icon_color(mut self, color: Color) -> Self {
        self.modal.icon_color = Some(color);
        self
    }

    /// How wide the modal is at most, which defaults to [`Width::Medium`] for a confirmation or
    /// a slide-over, and to [`Width::TwoExtraLarge`] for a modal with fields.
    pub fn modal_width(mut self, width: Width) -> Self {
        self.modal.width = Some(width);
        self
    }

    /// Aligns the modal's icon, heading and description, and its buttons: [`Alignment::Center`] for a
    /// short confirmation, [`Alignment::Start`] or [`Alignment::End`]. It defaults to the center for a
    /// modal of [`Width::Small`], and to the start otherwise, with the buttons at the end.
    pub fn modal_alignment(mut self, alignment: Alignment) -> Self {
        self.modal.alignment = Some(alignment);
        self
    }

    /// Keeps the modal's heading in view while a long content scrolls under it, as a slide-over's
    /// stays.
    pub fn sticky_modal_header(mut self) -> Self {
        self.modal.sticky_header = true;
        self
    }

    /// Keeps the modal's buttons in view while a long content scrolls above them, as a slide-over's
    /// stay.
    pub fn sticky_modal_footer(mut self) -> Self {
        self.modal.sticky_footer = true;
        self
    }

    /// Leaves the modal open when the user clicks outside it, for a form that would be costly to
    /// fill again. Escape, the close button and Cancel still close it.
    pub fn without_closing_by_clicking_away(mut self) -> Self {
        self.modal.without_closing_by_clicking_away = true;
        self
    }

    /// Opens the modal as a panel that slides over from the side of the page, which leaves room for
    /// a long form.
    pub fn slide_over(mut self) -> Self {
        self.modal.slide_over = true;
        self
    }

    /// Slides the modal over from `position`, such as [`SlideOverPosition::Start`] for an action
    /// that the start of a row triggers, rather than from the end of the page.
    pub fn slide_over_position(mut self, position: SlideOverPosition) -> Self {
        self.modal.slide_over = true;
        self.modal.slide_over_position = Some(position);
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::entries::TextEntry;
    use crate::model_column::fixtures::Post;

    #[test]
    fn the_modal_carries_its_heading_description_button_icon_and_width() {
        let definition = ActionDefinition::<(), ()>::new()
            .requires_confirmation()
            .modal_heading("Publish the post?")
            .modal_description("Readers see it at once.")
            .modal_submit_action_label("Publish")
            .modal_icon(Icon::Send)
            .modal_icon_color(Color::Success)
            .modal_width(Width::Large)
            .modal_alignment(Alignment::Center)
            .sticky_modal_header()
            .sticky_modal_footer()
            .without_closing_by_clicking_away()
            .slide_over_position(SlideOverPosition::Start);
        let schema = serde_json::to_value(definition.to_schema("publish")).unwrap();
        assert_eq!(schema["modalHeading"], json!("Publish the post?"));
        assert_eq!(schema["modalDescription"], json!("Readers see it at once."));
        assert_eq!(schema["modalSubmitActionLabel"], json!("Publish"));
        assert_eq!(schema["modalIcon"], json!("send"));
        assert_eq!(schema["modalIconColor"], json!("success"));
        assert_eq!(schema["modalWidth"], json!("lg"));
        assert_eq!(schema["modalAlignment"], json!("center"));
        assert_eq!(schema["stickyModalHeader"], json!(true));
        assert_eq!(schema["stickyModalFooter"], json!(true));
        assert_eq!(schema["withoutClosingByClickingAway"], json!(true));
        assert_eq!(schema["slideOver"], json!(true));
        assert_eq!(schema["slideOverPosition"], json!("start"));
    }

    #[test]
    fn the_renderer_picks_the_modal_defaults() {
        let schema = serde_json::to_value(ActionDefinition::<(), ()>::new().to_schema("publish")).unwrap();
        for key in [
            "modalHeading",
            "modalDescription",
            "modalSubmitActionLabel",
            "modalIcon",
            "modalIconColor",
            "modalWidth",
            "modalAlignment",
            "stickyModalHeader",
            "stickyModalFooter",
            "withoutClosingByClickingAway",
            "slideOver",
            "slideOverPosition",
            "modalContent",
            "recordModal",
        ] {
            assert!(schema.get(key).is_none(), "{key}");
        }
    }

    #[test]
    fn a_record_modal_words_and_shows_each_record() {
        let definition = ActionDefinition::<Post, ()>::new()
            .modal_heading_with(|_| "Publish it?".into())
            .modal_description_with(|_| "It goes live.".into())
            .content(Infolist::new().components((TextEntry::new(Post::TITLE),)));
        assert!(definition.record_modal.is_set());
        assert_eq!(
            serde_json::to_value(definition.record_modal.content_schema()).unwrap()["components"][0]["name"],
            json!("title")
        );

        let attributes = Map::from_iter([("title".to_owned(), json!("Hello"))]);
        let mut modal = schema::ActionModal::default();
        crate::entries::tests::ready(definition.record_modal.apply(&mut modal, &(), &Post, &attributes)).unwrap();
        assert_eq!(modal.heading.as_deref(), Some("Publish it?"));
        assert_eq!(modal.description.as_deref(), Some("It goes live."));
        assert_eq!(modal.content.unwrap().values["title"], json!("Hello"));
    }

    #[test]
    #[should_panic(expected = "an action's modal shows its content at once, so it has no lazy section")]
    fn a_modal_content_has_no_lazy_section() {
        use crate::form::Section;
        let _ = ActionDefinition::<Post, ()>::new().content(
            Infolist::new().components((Section::new("Later").lazy().schema((TextEntry::new(Post::TITLE),)),)),
        );
    }
}
