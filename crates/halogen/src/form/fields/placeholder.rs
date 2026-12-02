use std::marker::PhantomData;

use crate::form::{Field, FormComponent, Operation};
use crate::schema::{self, ColumnSpan};

/// Read-only text under a label. It is no column's field: it writes nothing, so it binds to no
/// column and takes a name of its own. It shows its `content`, or else the record's value of the
/// attribute it is named after, such as the time a post was created.
///
/// ```ignore
/// Placeholder::new("notice").content("Published posts are visible to everyone.")
/// Placeholder::new("created_at").label("Created").hidden_on(Operation::Create)
/// ```
pub struct Placeholder<M> {
    field: Field,
    content: Option<String>,
    model: PhantomData<fn() -> M>,
}

impl<M> Placeholder<M> {
    pub fn new(name: &'static str) -> Self {
        Self {
            field: Field::new(name, true),
            content: None,
            model: PhantomData,
        }
    }

    /// Sets the text to show.
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets the label. It defaults to the name, as in "Created at".
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.field.set_label(label.into());
        self
    }

    /// Hides the text on the create or edit page.
    pub fn hidden_on(mut self, operation: Operation) -> Self {
        self.field.hide_on(operation);
        self
    }

    /// Shows a hint below the text.
    pub fn helper_text(mut self, text: impl Into<String>) -> Self {
        self.field.set_helper_text(text.into());
        self
    }

    /// Sets how many grid columns the text spans.
    pub fn column_span(mut self, span: u8) -> Self {
        self.field.set_column_span(ColumnSpan::Columns(span));
        self
    }

    /// Spans every grid column.
    pub fn column_span_full(mut self) -> Self {
        self.field.set_column_span(ColumnSpan::Full);
        self
    }
}

impl<M: 'static> FormComponent<M> for Placeholder<M> {
    fn to_schema(&self) -> schema::Component {
        schema::Placeholder {
            field: self.field.base(),
            content: self.content.clone(),
        }
        .into()
    }

    fn fields(&self) -> Vec<&Field> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, TextInput};
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_placeholder_shows_its_content() {
        let notice = Placeholder::<Post>::new("notice")
            .label("Note")
            .content("Published posts are visible to everyone.")
            .column_span_full();
        assert_eq!(
            serde_json::to_value(notice.to_schema()).unwrap(),
            json!({
                "component": "Placeholder",
                "name": "notice",
                "label": "Note",
                "required": false,
                "columnSpan": "full",
                "content": "Published posts are visible to everyone.",
            })
        );
    }

    #[test]
    fn a_placeholder_writes_nothing() {
        let form = Form::<Post>::new().components((
            Placeholder::new("created_at").hidden_on(Operation::Create),
            TextInput::new(Post::TITLE),
        ));
        assert_eq!(form.writable(Operation::Edit), ["title"]);
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(schema["components"][0]["label"], json!("Created at"));
        assert_eq!(schema["components"][0]["hiddenOn"], json!(["create"]));
        assert!(schema["components"][0].get("content").is_none());
    }
}
