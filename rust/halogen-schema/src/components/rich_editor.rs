use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};
use crate::{Icon, IconNodes};

/// A rich text editor. Its value is HTML, or with `json`, TipTap's JSON document, or `null` when the
/// column takes it and the editor is empty. An image the user attaches uploads as a file upload's
/// does, and the editor submits its token as the image's `data-id` (the `id` attribute of a JSON
/// image node) until the save stores the file under a path.
///
/// An image with a caption is a `<figure><img><figcaption>` (a `figure` node that holds an `image`
/// and a `figcaption` node of inline content). Neither element has an attribute, and an image without
/// a caption is stored alone. The caption is text of the content: the length limits count it, a search
/// of the column finds it, and it has a line of its own in the content's plain text. The image's `alt`
/// is none of that. The server cleans each element by itself, as
/// `conformance/vectors/rich-text-captions.json` has it, and a figure goes with its image.
///
/// A custom block is a `<div data-type="customBlock" data-id="{id}" data-config="{json}">` (a
/// `customBlock` node with `id` and `config`), whose form and preview the server gives under the
/// field's URL; a mention is TipTap's `<span data-type="mention" data-id data-label>`; and a merge
/// tag is a `<span data-type="mergeTag" data-id="{name}">` (a `mergeTag` node with `id`).
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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
    /// The most characters that the content's text may have. A caption counts. The markup,
    /// the images and the line ends don't, as `conformance/vectors/rich-text-lengths.json` has it.
    pub max_length: Option<usize>,
    /// The fewest characters that the content's text may have.
    pub min_length: Option<usize>,
    /// The toolbar's buttons and dropdowns, in groups. The tools that don't fit the toolbar's width
    /// move into an overflow menu at its end.
    pub toolbar_buttons: Vec<Vec<RichEditorToolbarItem>>,
    /// The MIME types of the images the user may attach. The server checks each upload's content.
    pub file_attachments_accepted_file_types: Vec<String>,
    /// The largest image the user may attach, in kilobytes of 1,024 bytes.
    pub file_attachments_max_size: Option<u32>,
    /// Whether the toolbar scrolls away with the content rather than staying at the top of the view
    /// while the editor is in it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_sticky_toolbar: bool,
    /// The tools that show beside the cursor while it is in a node, by the node's TipTap name, such as
    /// `table` or `paragraph`, in the order they apply.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub floating_toolbars: BTreeMap<String, Vec<RichEditorTool>>,
    /// The editor's least height, a CSS length, `10rem` unless set.
    pub min_height: Option<String>,
    /// The editor's greatest height, a CSS length, past which its content scrolls.
    pub max_height: Option<String>,
    /// Whether the user resizes an image by its handles, which stores its width and height.
    #[serde(default, skip_serializing_if = "is_false")]
    pub resizable_images: bool,
    /// The URL schemes a link may take beside `http`, `https`, `mailto` and `tel`, such as `ftp`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub link_protocols: Vec<String>,
    /// The colors that the text color tool offers, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text_colors: Vec<TextColor>,
    /// The names that the editor's TipTap extensions are registered under, which it loads from the registry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<String>,
    /// The custom blocks that the user inserts, in the order the custom blocks tool lists them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom_blocks: Vec<RichEditorBlock>,
    /// Whether the user mentions records by typing `@`, which the server searches at
    /// `{resource}/fields/{name}/mentions?search=..`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mentions: bool,
    /// The merge tags that the user inserts by typing `{{` or from the merge tags tool, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merge_tags: Vec<MergeTag>,
    /// Whether the users who may edit a record write the field together, as one Yjs document of
    /// TipTap's collaboration extension, in the field `default` of the document. On a record's edit
    /// page that has a presence channel, `halogen.{panel}.{resource}.{key}`, the editor syncs its
    /// document at `{record}/fields/{name}/collaboration` ([`CollaborationSync`],
    /// [`CollaborationUpdate`]) and hears the others' updates ([`CollaborationUpdated`]) on the
    /// private channel `halogen-collaboration.{panel}.{resource}.{key}.{name}`, where the carets
    /// travel as `client-awareness` events of Yjs's awareness protocol, in base64, whose state's
    /// `user` is the user's `PresenceMember`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collaborative: bool,
}

builtin!(RichEditor);

/// A custom block that an editor declares. Its form, which the user fills as they insert or edit
/// the block, is at `{resource}/fields/{field}/blocks/{id}`, and a `POST` there with the form's
/// values answers its config and preview ([`RichEditorBlockPreview`]). A `POST` to
/// `{resource}/fields/{field}/blocks/{id}/preview` with a config that the content holds answers its
/// preview without the form's rules.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RichEditorBlock {
    /// What the content stores as the block's `data-id`.
    pub id: String,
    /// What the custom blocks tool and the block's frame call it.
    pub label: String,
    /// The icon beside its label in the custom blocks tool.
    pub icon: Option<Icon>,
}

/// The form of a custom block, which its modal shows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RichEditorBlockForm {
    /// The modal's heading: the block's label.
    pub heading: String,
    /// The block's form.
    pub form: crate::Form,
    /// The drawings of the icons that the form names.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

/// A custom block's config as the server validated it, and the HTML that the editor previews it
/// with, which the block renders.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RichEditorBlockPreview {
    /// The config, which the content stores as the block's `data-config`.
    pub config: serde_json::Value,
    /// The block's preview, HTML that the application renders and trusts.
    pub preview: String,
}

/// A collaborative document's draft, which `GET {record}/fields/{name}/collaboration` answers:
/// with `?state_vector=`, a Yjs state vector in base64, what the draft holds beyond it, or else the
/// whole draft.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollaborationSync {
    /// The update, in Yjs's first encoding and base64, or `null` when the document has no draft yet.
    pub update: Option<String>,
}

/// An update of a collaborative document that a browser sends: `POST
/// {record}/fields/{name}/collaboration`, which [`CollaborationAccepted`] answers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollaborationUpdate {
    /// The update, in Yjs's first encoding and base64.
    pub update: String,
    /// Whether the update is the document's first content, from the field's saved value, which
    /// starts its draft unless another browser started it first.
    #[serde(default, skip_serializing_if = "is_false")]
    pub initial: bool,
}

/// Whether the draft took an update. One that it didn't take, an initial update of a document that
/// has a draft, or an update of a document whose draft is gone, tells the browser to sync again.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollaborationAccepted {
    /// Whether the draft took the update.
    pub accepted: bool,
}

/// What the others' browsers hear of an update that a browser sent, as the message
/// `halogen.collaboration` on the document's channel: the update itself while it is small, or
/// `null` for one too big for a broadcast, which each browser then fetches as [`CollaborationSync`]
/// by its state vector.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollaborationUpdated {
    /// The update, in Yjs's first encoding and base64.
    pub update: Option<String>,
}

/// A merge tag of a rich editor or a text input, which the value holds by its name and the
/// application replaces with the tag's own value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MergeTag {
    /// The name that the value holds.
    pub name: String,
    /// What the menu calls it. A rich editor shows it in the content too, written `{{ label }}`.
    pub label: String,
}

/// A button of the toolbar, or a dropdown of buttons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RichEditorToolbarItem {
    /// A button.
    Tool(RichEditorTool),
    /// A dropdown of buttons.
    Group(ToolbarButtonGroup),
}

impl From<RichEditorTool> for RichEditorToolbarItem {
    fn from(tool: RichEditorTool) -> Self {
        Self::Tool(tool)
    }
}

impl From<ToolbarButtonGroup> for RichEditorToolbarItem {
    fn from(group: ToolbarButtonGroup) -> Self {
        Self::Group(group)
    }
}

/// A dropdown of the toolbar, as Filament's `ToolbarButtonGroup`: a trigger that shows the icon of
/// its active tool, or `icon`, and opens its tools.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolbarButtonGroup {
    /// What the trigger is named.
    pub label: String,
    /// The tools that the dropdown holds.
    pub tools: Vec<RichEditorTool>,
    /// The trigger's icon, which stays as the active tool changes.
    pub icon: Option<Icon>,
    /// Whether the dropdown lists its tools by their labels beside their icons.
    #[serde(default, skip_serializing_if = "is_false")]
    pub textual_buttons: bool,
}

/// A color of the text color tool, stored as the text's `data-color`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextColor {
    /// The key that the content stores.
    pub name: String,
    /// What the tool names the color, or for one of the default colors, which the panel names in
    /// its own words, nothing.
    pub label: Option<String>,
    /// The CSS color in light mode.
    pub color: String,
    /// The CSS color in dark mode.
    pub dark_color: String,
}

/// A button of a rich editor's toolbar, named as Filament's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
    /// Highlighted text, in a `<mark>`.
    Highlight,
    /// Text in one of the editor's text colors.
    TextColor,
    /// Small print, in a `<small>`.
    Small,
    /// A plain paragraph.
    Paragraph,
    /// A lead paragraph, which opens an article.
    Lead,
    /// A first-level heading.
    H1,
    /// A second-level heading.
    H2,
    /// A third-level heading.
    H3,
    /// A fourth-level heading.
    H4,
    /// A fifth-level heading.
    H5,
    /// A sixth-level heading.
    H6,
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
    /// A collapsible section, with its summary.
    Details,
    /// A table of three columns and two rows, the first a header row.
    Table,
    /// A column before the cursor's.
    TableAddColumnBefore,
    /// A column after the cursor's.
    TableAddColumnAfter,
    /// Deletes the cursor's column.
    TableDeleteColumn,
    /// A row above the cursor's.
    TableAddRowBefore,
    /// A row below the cursor's.
    TableAddRowAfter,
    /// Deletes the cursor's row.
    TableDeleteRow,
    /// Merges the selected cells.
    TableMergeCells,
    /// Splits the merged cell at the cursor.
    TableSplitCell,
    /// Turns the first row into a header row, or back.
    TableToggleHeaderRow,
    /// Turns the cursor's cell into a header cell, or back.
    TableToggleHeaderCell,
    /// Deletes the table.
    TableDelete,
    /// A grid of two columns.
    Grid,
    /// A column before the cursor's in a grid.
    GridAddColumnBefore,
    /// A column after the cursor's in a grid.
    GridAddColumnAfter,
    /// Deletes the cursor's grid column and its content.
    GridDeleteColumn,
    /// Deletes the grid, keeping its content.
    GridDelete,
    /// Files attached into the content, which upload before the save.
    AttachFiles,
    /// A menu of the custom blocks, each of which opens its form and inserts the block.
    CustomBlocks,
    /// A menu of the merge tags, each of which inserts its tag.
    MergeTags,
    /// Removes the selection's formatting.
    ClearFormatting,
    /// Undoes the last change.
    Undo,
    /// Redoes the change that undo took back.
    Redo,
}
