use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A Markdown editor: a textarea with a toolbar that inserts Markdown, and a preview. Its value is
/// the Markdown as written, which the preview sanitizes when it renders it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MarkdownEditor {
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends for an empty editor.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,
    /// The toolbar's buttons, in groups.
    pub toolbar_buttons: Vec<Vec<MarkdownEditorTool>>,
}

builtin!(MarkdownEditor);

/// A button of a Markdown editor's toolbar, named as Filament's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum MarkdownEditorTool {
    Bold,
    Italic,
    Strike,
    Link,
    Heading,
    Blockquote,
    CodeBlock,
    BulletList,
    OrderedList,
    Table,
    Undo,
    Redo,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let notes = round_trip(BuiltinComponent::MarkdownEditor(MarkdownEditor {
            field: field("notes"),
            nullable: true,
            max_length: Some(10_000),
            min_length: None,
            toolbar_buttons: vec![
                vec![MarkdownEditorTool::Bold, MarkdownEditorTool::Heading],
                vec![MarkdownEditorTool::CodeBlock],
            ],
        }));
        assert_eq!(notes["component"], json!("MarkdownEditor"));
        assert_eq!(notes["nullable"], json!(true));
        assert_eq!(notes["maxLength"], json!(10_000));
        assert_eq!(notes["toolbarButtons"], json!([["bold", "heading"], ["codeBlock"]]));
        assert!(notes.get("minLength").is_none());
    }
}
