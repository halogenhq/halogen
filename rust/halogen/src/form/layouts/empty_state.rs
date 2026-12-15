use std::marker::PhantomData;

use super::content;
use crate::i18n::Label;
use crate::schema::{self, ColumnSpan, Icon, Responsive, Visibility};

/// A placeholder among a form's components for something that has nothing to show yet, with an
/// icon, a heading and a description. It writes nothing.
///
/// ```ignore
/// EmptyState::new("No sponsor yet")
///     .description("A sponsor block appears here once the issue has one.")
///     .icon(Icon::Megaphone)
///     .visible_when(field(Issue::sponsor_id).blank())
/// ```
pub struct EmptyState<M> {
    heading: Label,
    description: Option<Label>,
    icon: Option<Icon>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    visibility: Visibility,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for EmptyState<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EmptyState")
            .field("heading", &self.heading)
            .field("description", &self.description)
            .finish_non_exhaustive()
    }
}

impl<M> EmptyState<M> {
    /// A placeholder headed `heading`, which says what has nothing to show, as words or a key of the
    /// application's [`Catalog`](crate::i18n::Catalog).
    pub fn new(heading: impl Into<Label>) -> Self {
        Self {
            heading: heading.into(),
            description: None,
            icon: None,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            visibility: Visibility::default(),
            model: PhantomData,
        }
    }

    /// Shows `description` under the heading, such as what to do next.
    pub fn description(mut self, description: impl Into<Label>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Shows `icon` above the heading.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    fn to_builtin(&self) -> schema::EmptyState {
        schema::EmptyState {
            heading: self.heading.text(),
            description: self.description.as_ref().map(Label::text),
            icon: self.icon,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.visibility.clone(),
        }
    }
}

content!(EmptyState, "placeholder");

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{FormComponent, Operation};
    use crate::i18n::TestCatalog;
    use crate::model_column::fixtures::Post;

    #[test]
    fn an_empty_state_writes_nothing() {
        let empty = EmptyState::<Post>::new("No comments yet")
            .description("Comments show here once readers write some.")
            .icon(Icon::Inbox)
            .hidden_on(Operation::Create);
        assert!(FormComponent::<Post>::fields(&empty).is_empty());
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&empty)).unwrap(),
            json!({
                "component": "EmptyState",
                "heading": "No comments yet",
                "description": "Comments show here once readers write some.",
                "icon": "inbox",
                "hiddenOn": ["create"],
            })
        );
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    fn its_words_read_in_the_requests_locale(_app: laravel::Application) {
        let empty = EmptyState::<Post>::new(TestCatalog::Calendar).description(TestCatalog::Calendar);
        let shown = || serde_json::to_value(FormComponent::<Post>::to_schema(&empty)).unwrap();
        assert_eq!(
            shown(),
            json!({ "component": "EmptyState", "heading": "Calendar", "description": "Calendar" })
        );
        crate::i18n::set_locale("vi");
        assert_eq!(
            shown(),
            json!({ "component": "EmptyState", "heading": "Lịch", "description": "Lịch" })
        );
    }
}
