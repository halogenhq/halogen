use std::marker::PhantomData;

use super::hide_within;
use crate::form::{Condition, Field, FormComponent, Operation};
use crate::schema::{self, Breakpoints, Color, ColumnSpan, Icon, Status, Visibility};

/// A notice among a form's components, such as a warning about what saving does. It writes
/// nothing. Its `status` gives it a color and an icon, which [`color`](Self::color) and
/// [`icon`](Self::icon) replace.
///
/// ```ignore
/// Callout::new("Saving publishes the post")
///     .description("Readers see it at once.")
///     .status(Status::Warning)
///     .visible_when(field(Post::published).is_true())
/// ```
pub struct Callout<M> {
    heading: String,
    description: Option<String>,
    status: Option<Status>,
    icon: Option<Icon>,
    color: Option<Color>,
    column_span: Breakpoints<ColumnSpan>,
    column_start: Breakpoints<u8>,
    visibility: Visibility,
    model: PhantomData<fn() -> M>,
}

impl<M> Callout<M> {
    /// A callout headed `heading`.
    pub fn new(heading: impl Into<String>) -> Self {
        Self {
            heading: heading.into(),
            description: None,
            status: None,
            icon: None,
            color: None,
            column_span: Breakpoints::default(),
            column_start: Breakpoints::default(),
            visibility: Visibility::default(),
            model: PhantomData,
        }
    }

    /// Shows `description` below the heading.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Says what kind of notice it is, such as `Status::Warning`, which gives it its color and
    /// icon. Screen readers announce it before the heading.
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }

    /// Shows `icon` beside the text, rather than the status's.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Colors the notice, rather than in the status's color, or without a status, in `Color::Gray`.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets how many of its parent's grid columns the callout spans: a number from the `sm`
    /// breakpoint up, or [`Breakpoints`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Breakpoints<ColumnSpan>>) -> Self {
        self.column_span = span.into();
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.column_span = Breakpoints::all(ColumnSpan::Full);
        self
    }

    /// Starts the callout at a column of its parent's grid: a number from the `sm` breakpoint up,
    /// or [`Breakpoints`] of them.
    pub fn column_start(mut self, start: impl Into<Breakpoints<u8>>) -> Self {
        self.column_start = start.into();
        self
    }

    /// Hides the callout on the create, edit or View page.
    pub fn hidden_on(mut self, operation: Operation) -> Self {
        self.add_visibility(&Visibility {
            hidden_on: vec![operation],
            ..Visibility::default()
        });
        self
    }

    /// Shows the callout only while `condition` holds over the form's live values, as a field's
    /// [`visible_when`](crate::form::TextInput::visible_when) does. Each call adds a condition that
    /// must hold.
    pub fn visible_when(mut self, condition: Condition<M>) -> Self {
        self.add_visibility(&Visibility {
            visible_when: Some(condition.into()),
            ..Visibility::default()
        });
        self
    }

    /// Hides the callout while `condition` holds. Each call adds a condition that hides it.
    pub fn hidden_when(mut self, condition: Condition<M>) -> Self {
        self.add_visibility(&Visibility {
            hidden_when: Some(condition.into()),
            ..Visibility::default()
        });
        self
    }

    fn add_visibility(&mut self, layout: &Visibility) {
        let visibility = &mut self.visibility;
        hide_within(
            &mut visibility.hidden_on,
            &mut visibility.visible_when,
            &mut visibility.hidden_when,
            layout,
        );
    }
}

impl<M: 'static> FormComponent<M> for Callout<M> {
    fn to_schema(&self) -> schema::Component {
        schema::Callout {
            heading: self.heading.clone(),
            description: self.description.clone(),
            status: self.status,
            icon: self.icon,
            color: self.color,
            column_span: self.column_span,
            column_start: self.column_start,
            visibility: self.visibility.clone(),
        }
        .into()
    }

    fn fields(&self) -> Vec<&Field> {
        Vec::new()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.add_visibility(layout);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::layouts::group::Group;
    use crate::form::{Form, Toggle, field};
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
        assert_eq!(form.writable(Operation::Edit), ["published"]);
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
        let tip = serde_json::to_value(FormComponent::<Post>::to_schema(&tip)).unwrap();
        assert_eq!((&tip["icon"], &tip["color"]), (&json!("info"), &json!("primary")));
        assert_eq!(tip["columnSpan"], json!({ "sm": 1 }));
        assert_eq!(tip["hiddenWhen"], json!({ "op": "isTrue", "field": "published" }));
    }
}
