package schema

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
)

// RichEditor is a rich text editor. Its value is HTML, or with JSON, TipTap's JSON document, or
// `null` when the column takes it and the editor is empty. An image the user attaches uploads as a
// file upload's does, and the editor submits its token as the image's `data-id` until the save
// stores the file under a path.
//
// An image with a caption is a `<figure><img><figcaption>`, in JSON a `figure` node that holds an
// `image` and a `figcaption` node of inline content. Neither element has an attribute, and an image
// without a caption is stored alone. The caption is text of the content: the length limits count it,
// a search of the column finds it, and it has a line of its own in the content's plain text. The
// image's `alt` is none of that.
//
// A custom block is a `<div data-type="customBlock" data-id="{id}" data-config="{json}">`, whose form
// and preview the server gives under the field's URL; a mention is TipTap's
// `<span data-type="mention" data-id data-label>`; and a merge tag is a
// `<span data-type="mergeTag" data-id="{name}">`.
type RichEditor struct {
	FieldBase

	// Collaborative is whether the users who may edit a record write the field together, as one Yjs
	// document of TipTap's collaboration extension.
	Collaborative *bool `json:"collaborative,omitzero"`
	// CustomBlocks is the custom blocks that the user inserts, in the order the custom blocks tool
	// lists them.
	CustomBlocks []RichEditorBlock `json:"customBlocks,omitzero"`
	// FileAttachmentsAcceptedFileTypes is the MIME types of the images the user may attach. The
	// server checks each upload's content.
	FileAttachmentsAcceptedFileTypes []string `json:"fileAttachmentsAcceptedFileTypes"`
	// FileAttachmentsMaxSize is the largest image the user may attach, in kilobytes of 1,024 bytes.
	FileAttachmentsMaxSize *int `json:"fileAttachmentsMaxSize,omitzero"`
	// FloatingToolbars is the tools that show beside the cursor while it is in a node, by the node's
	// TipTap name, such as `table` or `paragraph`, in the order they apply.
	FloatingToolbars map[string][]RichEditorTool `json:"floatingToolbars,omitzero"`
	// JSON is whether the column holds TipTap's JSON document rather than HTML.
	JSON *bool `json:"json,omitzero"`
	// LinkProtocols is the URL schemes a link may take beside `http`, `https`, `mailto` and `tel`,
	// such as `ftp`.
	LinkProtocols []string `json:"linkProtocols,omitzero"`
	// MaxHeight is the editor's greatest height, a CSS length, past which its content scrolls.
	MaxHeight *string `json:"maxHeight,omitzero"`
	// MaxLength is the most characters that the content's text may have. A caption counts. The markup,
	// the images and the line ends don't, as `conformance/vectors/rich-text-lengths.json` has it.
	MaxLength *int64 `json:"maxLength,omitzero"`
	// Mentions is whether the user mentions records by typing `@`, which the server searches at
	// `{resource}/fields/{name}/mentions?search=..`.
	Mentions *bool `json:"mentions,omitzero"`
	// MergeTags is the merge tags that the user inserts by typing `{{` or from the merge tags tool, in
	// order.
	MergeTags []MergeTag `json:"mergeTags,omitzero"`
	// MinHeight is the editor's least height, a CSS length, `10rem` unless set.
	MinHeight *string `json:"minHeight,omitzero"`
	// MinLength is the fewest characters that the content's text may have.
	MinLength *int64 `json:"minLength,omitzero"`
	// Nullable is whether the column takes `null`, which the renderer sends for an empty editor.
	Nullable *bool `json:"nullable,omitzero"`
	// Extensions are the names that the editor's TipTap extensions are registered under, which it loads from the registry.
	Extensions []string `json:"extensions,omitzero"`
	// ResizableImages is whether the user resizes an image by its handles, which stores its width and
	// height.
	ResizableImages *bool `json:"resizableImages,omitzero"`
	// TextColors is the colors that the text color tool offers, in order.
	TextColors []TextColor `json:"textColors,omitzero"`
	// ToolbarButtons is the toolbar's buttons and dropdowns, in groups.
	ToolbarButtons [][]RichEditorToolbarItem `json:"toolbarButtons"`
	// WithoutStickyToolbar is whether the toolbar scrolls away with the content rather than staying
	// at the top of the view while the editor is in it.
	WithoutStickyToolbar *bool `json:"withoutStickyToolbar,omitzero"`
}

// RichEditorTool is a button of a rich editor's toolbar, named as Filament's.
type RichEditorTool string

// The values of RichEditorTool.
const (
	RichEditorToolBold                  RichEditorTool = "bold"
	RichEditorToolItalic                RichEditorTool = "italic"
	RichEditorToolUnderline             RichEditorTool = "underline"
	RichEditorToolStrike                RichEditorTool = "strike"
	RichEditorToolSubscript             RichEditorTool = "subscript"
	RichEditorToolSuperscript           RichEditorTool = "superscript"
	RichEditorToolCode                  RichEditorTool = "code"
	RichEditorToolLink                  RichEditorTool = "link"
	RichEditorToolHighlight             RichEditorTool = "highlight"
	RichEditorToolTextColor             RichEditorTool = "textColor"
	RichEditorToolSmall                 RichEditorTool = "small"
	RichEditorToolParagraph             RichEditorTool = "paragraph"
	RichEditorToolLead                  RichEditorTool = "lead"
	RichEditorToolH1                    RichEditorTool = "h1"
	RichEditorToolH2                    RichEditorTool = "h2"
	RichEditorToolH3                    RichEditorTool = "h3"
	RichEditorToolH4                    RichEditorTool = "h4"
	RichEditorToolH5                    RichEditorTool = "h5"
	RichEditorToolH6                    RichEditorTool = "h6"
	RichEditorToolAlignStart            RichEditorTool = "alignStart"
	RichEditorToolAlignCenter           RichEditorTool = "alignCenter"
	RichEditorToolAlignEnd              RichEditorTool = "alignEnd"
	RichEditorToolAlignJustify          RichEditorTool = "alignJustify"
	RichEditorToolBlockquote            RichEditorTool = "blockquote"
	RichEditorToolCodeBlock             RichEditorTool = "codeBlock"
	RichEditorToolBulletList            RichEditorTool = "bulletList"
	RichEditorToolOrderedList           RichEditorTool = "orderedList"
	RichEditorToolHorizontalRule        RichEditorTool = "horizontalRule"
	RichEditorToolDetails               RichEditorTool = "details"
	RichEditorToolTable                 RichEditorTool = "table"
	RichEditorToolTableAddColumnBefore  RichEditorTool = "tableAddColumnBefore"
	RichEditorToolTableAddColumnAfter   RichEditorTool = "tableAddColumnAfter"
	RichEditorToolTableDeleteColumn     RichEditorTool = "tableDeleteColumn"
	RichEditorToolTableAddRowBefore     RichEditorTool = "tableAddRowBefore"
	RichEditorToolTableAddRowAfter      RichEditorTool = "tableAddRowAfter"
	RichEditorToolTableDeleteRow        RichEditorTool = "tableDeleteRow"
	RichEditorToolTableMergeCells       RichEditorTool = "tableMergeCells"
	RichEditorToolTableSplitCell        RichEditorTool = "tableSplitCell"
	RichEditorToolTableToggleHeaderRow  RichEditorTool = "tableToggleHeaderRow"
	RichEditorToolTableToggleHeaderCell RichEditorTool = "tableToggleHeaderCell"
	RichEditorToolTableDelete           RichEditorTool = "tableDelete"
	RichEditorToolGrid                  RichEditorTool = "grid"
	RichEditorToolGridAddColumnBefore   RichEditorTool = "gridAddColumnBefore"
	RichEditorToolGridAddColumnAfter    RichEditorTool = "gridAddColumnAfter"
	RichEditorToolGridDeleteColumn      RichEditorTool = "gridDeleteColumn"
	RichEditorToolGridDelete            RichEditorTool = "gridDelete"
	RichEditorToolAttachFiles           RichEditorTool = "attachFiles"
	RichEditorToolCustomBlocks          RichEditorTool = "customBlocks"
	RichEditorToolMergeTags             RichEditorTool = "mergeTags"
	RichEditorToolClearFormatting       RichEditorTool = "clearFormatting"
	RichEditorToolUndo                  RichEditorTool = "undo"
	RichEditorToolRedo                  RichEditorTool = "redo"
)

// RichEditorToolbarItem is a button of the toolbar, or a dropdown of buttons. It holds one of its
// fields.
type RichEditorToolbarItem struct {
	Tool  RichEditorTool
	Group *ToolbarButtonGroup
}

// MarshalJSONTo writes the dropdown, or the button's name.
func (i RichEditorToolbarItem) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case i.Group != nil:
		return json.MarshalEncode(enc, i.Group)
	case i.Tool != "":
		return enc.WriteToken(jsontext.String(string(i.Tool)))
	default:
		return errEmptyUnion
	}
}

// UnmarshalJSONFrom reads a button's name, or a dropdown.
func (i *RichEditorToolbarItem) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	if dec.PeekKind() == jsontext.KindString {
		var tool RichEditorTool
		if err := json.UnmarshalDecode(dec, &tool); err != nil {
			return err
		}
		*i = RichEditorToolbarItem{Tool: tool}

		return nil
	}
	group := new(ToolbarButtonGroup)
	if err := json.UnmarshalDecode(dec, group); err != nil {
		return err
	}
	*i = RichEditorToolbarItem{Group: group}

	return nil
}

// ToolbarButtonGroup is a dropdown of the toolbar, as Filament's ToolbarButtonGroup: a trigger that
// shows the icon of its active tool, or Icon, and opens its tools.
type ToolbarButtonGroup struct {
	// Icon is the trigger's icon, which stays as the active tool changes.
	Icon Icon `json:"icon,omitzero"`
	// Label is what the trigger is named.
	Label string `json:"label"`
	// TextualButtons is whether the dropdown lists its tools by their labels beside their icons.
	TextualButtons *bool `json:"textualButtons,omitzero"`
	// Tools is the tools that the dropdown holds.
	Tools []RichEditorTool `json:"tools"`
}

// TextColor is a color of the text color tool, stored as the text's `data-color`.
type TextColor struct {
	// Color is the CSS color in light mode.
	Color string `json:"color"`
	// DarkColor is the CSS color in dark mode.
	DarkColor string `json:"darkColor"`
	// Label is what the tool names the color, or for one of the default colors, which the panel names
	// in its own words, nothing.
	Label *string `json:"label,omitzero"`
	// Name is the key that the content stores.
	Name string `json:"name"`
}

// RichEditorBlock is a custom block that an editor declares. Its form, which the user fills as they
// insert or edit the block, is at `{resource}/fields/{field}/blocks/{id}`, and a `POST` there with
// the form's values answers its config and preview ([RichEditorBlockPreview]). A `POST` to
// `{resource}/fields/{field}/blocks/{id}/preview` with a config that the content holds answers its
// preview without the form's rules.
type RichEditorBlock struct {
	// Icon is the icon beside its label in the custom blocks tool.
	Icon Icon `json:"icon,omitzero"`
	// ID is what the content stores as the block's `data-id`.
	ID string `json:"id"`
	// Label is what the custom blocks tool and the block's frame call it.
	Label string `json:"label"`
}

// MergeTag is a merge tag of a rich editor or a text input, which the value holds by its name and
// the application replaces with the tag's own value.
type MergeTag struct {
	// Label is what the menu calls it. A rich editor shows it in the content too, written
	// `{{ label }}`.
	Label string `json:"label"`
	// Name is the name that the value holds.
	Name string `json:"name"`
}

// RichEditorBlockForm is the form of a custom block, which its modal shows.
type RichEditorBlockForm struct {
	// Form is the block's form.
	Form Form `json:"form"`
	// Heading is the modal's heading: the block's label.
	Heading string `json:"heading"`
	// IconNodes is the drawings of the icons that the form names.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
}

// RichEditorBlockPreview is a custom block's config as the server validated it, and the HTML that the
// editor previews it with, which the block renders.
type RichEditorBlockPreview struct {
	// Config is the config, which the content stores as the block's `data-config`.
	Config map[string]jsontext.Value `json:"config"`
	// Preview is the block's preview, HTML that the application renders and trusts.
	Preview string `json:"preview"`
}

// MarkdownEditor is a Markdown editor: a textarea with a toolbar that inserts Markdown, and a
// preview. Its value is the Markdown as written, which the preview sanitizes when it renders it. An
// image that the user attaches uploads as a file upload's does, and goes in as `![name](token)` until
// the save stores the file and puts its public URL in the token's place.
type MarkdownEditor struct {
	FieldBase

	// FileAttachmentsAcceptedFileTypes is the MIME types of the images the user may attach. The
	// server checks each upload's content.
	FileAttachmentsAcceptedFileTypes []string `json:"fileAttachmentsAcceptedFileTypes,omitzero"`
	// FileAttachmentsMaxSize is the largest image the user may attach, in kilobytes of 1,024 bytes.
	FileAttachmentsMaxSize *int `json:"fileAttachmentsMaxSize,omitzero"`
	// MaxHeight is the editor's greatest height, a CSS length, past which its text scrolls.
	MaxHeight *string `json:"maxHeight,omitzero"`
	// MaxLength is the most characters the value may have.
	MaxLength *int64 `json:"maxLength,omitzero"`
	// MinHeight is the editor's least height, a CSS length, `10rem` unless set.
	MinHeight *string `json:"minHeight,omitzero"`
	// MinLength is the fewest characters the value may have.
	MinLength *int64 `json:"minLength,omitzero"`
	// Nullable is whether the column takes `null`, which the renderer sends for an empty editor.
	Nullable *bool `json:"nullable,omitzero"`
	// ToolbarButtons is the toolbar's buttons, in groups.
	ToolbarButtons [][]MarkdownEditorTool `json:"toolbarButtons"`
}

// MarkdownEditorTool is a button of a Markdown editor's toolbar, named as Filament's.
type MarkdownEditorTool string

// The values of MarkdownEditorTool.
const (
	MarkdownEditorToolBold        MarkdownEditorTool = "bold"
	MarkdownEditorToolItalic      MarkdownEditorTool = "italic"
	MarkdownEditorToolStrike      MarkdownEditorTool = "strike"
	MarkdownEditorToolLink        MarkdownEditorTool = "link"
	MarkdownEditorToolHeading     MarkdownEditorTool = "heading"
	MarkdownEditorToolBlockquote  MarkdownEditorTool = "blockquote"
	MarkdownEditorToolCodeBlock   MarkdownEditorTool = "codeBlock"
	MarkdownEditorToolBulletList  MarkdownEditorTool = "bulletList"
	MarkdownEditorToolOrderedList MarkdownEditorTool = "orderedList"
	MarkdownEditorToolTable       MarkdownEditorTool = "table"
	MarkdownEditorToolAttachFiles MarkdownEditorTool = "attachFiles"
	MarkdownEditorToolUndo        MarkdownEditorTool = "undo"
	MarkdownEditorToolRedo        MarkdownEditorTool = "redo"
)
