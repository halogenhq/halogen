use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A rich text editor. Its value is HTML, or with `json`, TipTap's JSON document, or `null` when the
/// column takes it and the editor is empty. An image the user attaches uploads as a file upload's
/// does, and the editor submits its token as the image's `data-id` (the `id` attribute of a JSON
/// image node) until the save stores the file under a path.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RichEditor {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends for an empty editor.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// Whether the column holds TipTap's JSON document rather than HTML.
    #[serde(default, skip_serializing_if = "is_false")]
    pub json: bool,
    /// The toolbar's buttons, in groups.
    pub toolbar_buttons: Vec<Vec<RichEditorTool>>,
    /// The MIME types of the images the user may attach. The server checks each upload's content.
    pub file_attachments_accepted_file_types: Vec<String>,
    /// The largest image the user may attach, in kilobytes of 1,024 bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_attachments_max_size: Option<u32>,
}

builtin!(RichEditor);

/// A button of a rich editor's toolbar, named as Filament's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum RichEditorTool {
    /// Bold text.
    Bold,
    /// Italic text.
    Italic,
    /// Underlined text.
    Underline,
    /// Struck-through text.
    Strike,
    /// Subscript text.
    Subscript,
    /// Superscript text.
    Superscript,
    /// Inline code.
    Code,
    /// A link on the selection.
    Link,
    /// A plain paragraph.
    Paragraph,
    /// A first-level heading.
    H1,
    /// A second-level heading.
    H2,
    /// A third-level heading.
    H3,
    /// Text aligned to the start of the line.
    AlignStart,
    /// Centered text.
    AlignCenter,
    /// Text aligned to the end of the line.
    AlignEnd,
    /// Justified text.
    AlignJustify,
    /// A quotation.
    Blockquote,
    /// A block of code.
    CodeBlock,
    /// A bulleted list.
    BulletList,
    /// A numbered list.
    OrderedList,
    /// A horizontal rule.
    HorizontalRule,
    /// Files attached into the content, which upload before the save.
    AttachFiles,
    /// Removes the selection's formatting.
    ClearFormatting,
    /// Undoes the last change.
    Undo,
    /// Redoes the change that undo took back.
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
        let body = round_trip(BuiltinComponent::RichEditor(RichEditor {
            field: field("body"),
            nullable: true,
            json: true,
            toolbar_buttons: vec![
                vec![RichEditorTool::Bold, RichEditorTool::H2],
                vec![RichEditorTool::AttachFiles],
            ],
            file_attachments_accepted_file_types: vec!["image/png".into()],
            file_attachments_max_size: Some(1024),
        }));
        assert_eq!(body["component"], json!("RichEditor"));
        assert_eq!((&body["nullable"], &body["json"]), (&json!(true), &json!(true)));
        assert_eq!(body["toolbarButtons"], json!([["bold", "h2"], ["attachFiles"]]));
        assert_eq!(body["fileAttachmentsAcceptedFileTypes"], json!(["image/png"]));
        assert_eq!(body["fileAttachmentsMaxSize"], json!(1024));

        let html = round_trip(BuiltinComponent::RichEditor(RichEditor {
            field: field("body"),
            ..RichEditor::default()
        }));
        for absent in ["nullable", "json", "fileAttachmentsMaxSize"] {
            assert!(html.get(absent).is_none(), "{absent}");
        }
    }
}
