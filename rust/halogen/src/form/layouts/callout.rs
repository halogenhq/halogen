use std::marker::PhantomData;

use super::section::hide_action;
use super::{Shown, content, infolist_content};
use crate::action::form_action::FormActionEntry;
use crate::form::FormActions;
use crate::i18n::Label;
use crate::schema::{self, Color, ColumnSpan, Icon, Responsive, Status, Visibility};

/// A notice among a form's components, such as a warning about what saving does. It writes
/// nothing. Its `status` gives it a color and an icon, which [`color`](Self::color) and
/// [`icon`](Self::icon) replace, and it may offer form actions of its own.
///
/// ```ignore
/// Callout::new("Saving publishes the post")
///     .description("Readers see it at once.")
///     .status(Status::Warning)
///     .visible_when(field(Post::published).is_true())
///     .footer_actions(FormActions::new().add::<SchedulePost>())
/// ```
pub struct Callout<M> {
    spec: CalloutSpec,
    model: PhantomData<fn() -> M>,
}

struct CalloutSpec {
    heading: Label,
    description: Option<Label>,
    status: Option<Status>,
    icon: Option<Icon>,
    color: Option<Color>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    shown: Shown,
    footer_actions: Vec<FormActionEntry>,
    control_actions: Vec<FormActionEntry>,
}

impl<M> std::fmt::Debug for Callout<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Callout")
            .field("heading", &self.spec.heading)
            .field("description", &self.spec.description)
            .finish_non_exhaustive()
    }
}

impl<M> Callout<M> {
    /// A callout headed `heading`.
    pub fn new(heading: impl Into<Label>) -> Self {
        Self {
            spec: CalloutSpec {
                heading: heading.into(),
                description: None,
                status: None,
                icon: None,
                color: None,
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                shown: Shown::default(),
                footer_actions: Vec::new(),
                control_actions: Vec::new(),
            },
            model: PhantomData,
        }
    }

    /// Shows `description` below the heading.
    pub fn description(mut self, description: impl Into<Label>) -> Self {
        self.spec.description = Some(description.into());
        self
    }

    /// Says what kind of notice it is, such as `Status::Warning`, which gives it its color and
    /// icon. Screen readers announce it before the heading.
    pub fn status(mut self, status: Status) -> Self {
        self.spec.status = Some(status);
        self
    }

    /// Shows `icon` beside the text, rather than the status's.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.spec.icon = Some(icon);
        self
    }

    /// Colors the notice, rather than in the status's color, or without a status, in `Color::Gray`.
    pub fn color(mut self, color: Color) -> Self {
        self.spec.color = Some(color);
        self
    }
}

impl<M: Send + Sync + 'static> Callout<M> {
    /// The form actions under the description, as a row of [`FormActions`], such as "Test stream"
    /// under a notice about an online meetup's stream.
    pub fn footer_actions(mut self, actions: FormActions<M>) -> Self {
        self.spec.footer_actions = actions.into_entries();
        self.spec.hide_actions(&self.spec.shown.visibility.clone());
        self
    }

    /// The form actions at the end of the heading's row, as a row of [`FormActions`], such as one that
    /// dismisses the notice.
    pub fn control_actions(mut self, actions: FormActions<M>) -> Self {
        self.spec.control_actions = actions.into_entries();
        self.spec.hide_actions(&self.spec.shown.visibility.clone());
        self
    }
}

impl CalloutSpec {
    fn to_builtin(&self) -> schema::Callout {
        schema::Callout {
            heading: self.heading.text(),
            description: self.description.as_ref().map(Label::text),
            status: self.status,
            icon: self.icon,
            color: self.color,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.shown.visibility.clone(),
            footer_actions: self.footer_actions.iter().map(FormActionEntry::to_schema).collect(),
            control_actions: self.control_actions.iter().map(FormActionEntry::to_schema).collect(),
        }
    }

    fn content_actions(&self) -> Vec<&FormActionEntry> {
        self.control_actions.iter().chain(&self.footer_actions).collect()
    }

    fn hide_actions(&mut self, layout: &Visibility) {
        for action in self.control_actions.iter_mut().chain(&mut self.footer_actions) {
            hide_action(action, layout);
        }
    }
}

content!(Callout, CalloutSpec, "callout", actions);
infolist_content!(Callout, CalloutSpec, "callout");

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::layouts::group::Group;
    use crate::form::{Form, FormComponentSpec, Operation, Toggle, field};
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_callout_writes_nothing_and_shows_where_its_layout_does() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            Group::new()
                .hidden_on(Operation::View)
                .schema((Callout::new("Saving publishes the post")
                    .description("Readers see it at once.")
                    .status(Status::Warning)
                    .visible_when(field(Post::PUBLISHED).is_true()),)),
        ));
        assert_eq!(form.spec.writable(Operation::Edit), ["published"]);
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(
            schema["components"][1]["children"][0],
            json!({
                "component": "Callout",
                "heading": "Saving publishes the post",
                "description": "Readers see it at once.",
                "status": "warning",
                "hiddenOn": ["view"],
                "visibleWhen": { "op": "isTrue", "field": "published" },
            })
        );

        let tip = Callout::<Post>::new("Tip")
            .icon(Icon::Info)
            .color(Color::Primary)
            .column_span(1)
            .hidden_when(field(Post::PUBLISHED).is_true());
        let tip = serde_json::to_value(tip.spec.to_schema()).unwrap();
        assert_eq!((&tip["icon"], &tip["color"]), (&json!("info"), &json!("primary")));
        assert_eq!(tip["columnSpan"], json!({ "default": 1 }));
        assert_eq!(tip["hiddenWhen"], json!({ "op": "isTrue", "field": "published" }));
    }
}
