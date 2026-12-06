use std::marker::PhantomData;

use crate::form::rules::text_rules;
use crate::form::{Field, field};
use crate::model_column::{ModelColumn, Text};
use crate::schema::{self, MarkdownEditorTool};

/// The toolbar of a Markdown editor that sets none, as Filament's without its attachments.
const DEFAULT_TOOLBAR: &[&[MarkdownEditorTool]] = {
    use MarkdownEditorTool::*;
    &[
        &[Bold, Italic, Strike, Link],
        &[Heading],
        &[Blockquote, CodeBlock, BulletList, OrderedList],
        &[Table],
        &[Undo, Redo],
    ]
};

/// A Markdown editor for a text column: a textarea whose toolbar inserts Markdown, and a preview.
///
/// The column holds the Markdown as written, which may hold raw HTML: as in Filament, it is
/// sanitized when it is rendered, as the preview renders it, rather than when it is saved. Sanitize
/// it wherever you render it too.
pub struct MarkdownEditor<M> {
    field: Field,
    toolbar_buttons: Vec<Vec<MarkdownEditorTool>>,
    model: PhantomData<fn() -> M>,
}

impl<M> MarkdownEditor<M> {
    /// A Markdown editor that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        Self {
            field: Field::of(&column, <C::Value as Text>::NULLABLE),
            toolbar_buttons: DEFAULT_TOOLBAR.iter().map(|group| group.to_vec()).collect(),
            model: PhantomData,
        }
    }

    /// Sets the value the create page starts with, which a create also writes when the input leaves
    /// the field out. A required column needs one, unless the field is required on create.
    pub fn default(mut self, value: impl Into<String>) -> Self {
        self.field.set_default(value.into().into());
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(|user: &User| user.signature.clone())`. A create also writes it when the input leaves
    /// the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens.
    pub fn default_with<U, S>(mut self, default: impl Fn(&U) -> S + Send + Sync + 'static) -> Self
    where
        U: Send + Sync + 'static,
        S: Into<String>,
    {
        self.field.set_default_with(default, |value| Some(value.into().into()));
        self
    }

    /// Sets the toolbar's buttons, in groups, as in
    /// `toolbar_buttons(&[&[MarkdownEditorTool::Bold, MarkdownEditorTool::Italic], &[MarkdownEditorTool::Link]])`.
    pub fn toolbar_buttons(mut self, groups: &[&[MarkdownEditorTool]]) -> Self {
        self.toolbar_buttons = groups.iter().map(|group| group.to_vec()).collect();
        self
    }

    /// Takes `tools` off the toolbar.
    pub fn disable_toolbar_buttons(mut self, tools: &[MarkdownEditorTool]) -> Self {
        for group in &mut self.toolbar_buttons {
            group.retain(|tool| !tools.contains(tool));
        }
        self.toolbar_buttons.retain(|group| !group.is_empty());
        self
    }

    fn to_builtin(&self) -> schema::MarkdownEditor {
        let rules = self.field.field_rules();
        schema::MarkdownEditor {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            max_length: rules.max_length_hint(),
            min_length: rules.min_length_hint(),
            toolbar_buttons: self.toolbar_buttons.clone(),
        }
    }
}

field!(MarkdownEditor);
text_rules!(MarkdownEditor);

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::form::FormComponent;
    use crate::model_column::fixtures::Post;

    fn schema(field: MarkdownEditor<Post>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&field)).unwrap()
    }

    #[test]
    fn an_editor_sends_its_toolbar_and_length_hints() {
        let body = schema(MarkdownEditor::new(Post::BODY).max_length(10_000));
        assert_eq!(body["component"], json!("MarkdownEditor"));
        assert_eq!(body["nullable"], json!(true));
        assert_eq!(body["maxLength"], json!(10_000));
        assert_eq!(body["toolbarButtons"][0], json!(["bold", "italic", "strike", "link"]));

        let title = schema(
            MarkdownEditor::new(Post::TITLE)
                .toolbar_buttons(&[&[MarkdownEditorTool::Bold], &[MarkdownEditorTool::Table]])
                .disable_toolbar_buttons(&[MarkdownEditorTool::Table]),
        );
        assert!(title.get("nullable").is_none());
        assert_eq!(title["toolbarButtons"], json!([["bold"]]));
    }

    #[test]
    fn markdown_is_written_as_it_is() {
        let body = MarkdownEditor::new(Post::BODY);
        let raw = json!("<script>x</script> **bold**");
        assert_eq!(
            body.field.dehydrate_state(raw.clone()),
            raw,
            "it is sanitized when rendered"
        );
    }
}
