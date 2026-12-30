use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};

/// A Markdown editor: a textarea with a toolbar that inserts Markdown, and a preview. Its value is
/// the Markdown as written, which the preview sanitizes when it renders it. An image that the user
/// attaches uploads as a file upload's does, and goes in as `![name](token)` until the save stores
/// the file and puts its public URL in the token's place.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkdownEditor {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends for an empty editor.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The most characters the value may have.
    pub max_length: Option<usize>,
    /// The fewest characters the value may have.
    pub min_length: Option<usize>,
    /// The toolbar's buttons, in groups.
    pub toolbar_buttons: Vec<Vec<MarkdownEditorTool>>,
    /// The MIME types of the images the user may attach. The server checks each upload's content.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub file_attachments_accepted_file_types: Vec<String>,
    /// The largest image the user may attach, in kilobytes of 1,024 bytes.
    pub file_attachments_max_size: Option<u32>,
    /// The editor's least height, a CSS length, `10rem` unless set.
    pub min_height: Option<String>,
    /// The editor's greatest height, a CSS length, past which its text scrolls.
    pub max_height: Option<String>,
}

builtin!(MarkdownEditor);

/// A button of a Markdown editor's toolbar, named as Filament's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MarkdownEditorTool {
    /// Wraps the selection in `**`.
    Bold,
    /// Wraps the selection in `*`.
    Italic,
    /// Wraps the selection in `~~`.
    Strike,
    /// Makes the selection a link.
    Link,
    /// Starts the line with `## `.
    Heading,
    /// Starts the line with `> `.
    Blockquote,
    /// Fences the selection as code.
    CodeBlock,
    /// Starts the line with `- `.
    BulletList,
    /// Starts the line with `1. `.
    OrderedList,
    /// Inserts a table.
    Table,
    /// Images attached at the cursor, which upload before the save.
    AttachFiles,
    /// Undoes the last change.
    Undo,
    /// Redoes the change that undo took back.
    Redo,
}
