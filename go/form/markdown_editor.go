package form

import (
	"errors"
	"reflect"
	"slices"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/richtext"
	"halogenhq.dev/halogen/schema"
)

// As Filament's, without its attachments.
var defaultMarkdownToolbar = [][]schema.MarkdownEditorTool{
	{schema.MarkdownEditorToolBold, schema.MarkdownEditorToolItalic, schema.MarkdownEditorToolStrike, schema.MarkdownEditorToolLink},
	{schema.MarkdownEditorToolHeading},
	{schema.MarkdownEditorToolBlockquote, schema.MarkdownEditorToolCodeBlock, schema.MarkdownEditorToolBulletList, schema.MarkdownEditorToolOrderedList},
	{schema.MarkdownEditorToolTable},
	{schema.MarkdownEditorToolUndo, schema.MarkdownEditorToolRedo},
}

// MarkdownEditor is a Markdown editor for a text column: a textarea whose
// toolbar inserts Markdown, and a preview. The column holds the Markdown as
// written, which may hold raw HTML: as in Filament, it is sanitized where it
// is rendered, as the preview renders it, rather than when it is saved.
//
// While its toolbar holds schema.MarkdownEditorToolAttachFiles, which the
// default toolbar leaves out, the user attaches images, which upload as a
// [FileUpload]'s files do and take its tamper protection: the editor inserts
// each as ![name](token), and the save stores the file on the public disk
// and writes its URL in the token's place. An image whose URL is on the
// attachments' disk must be one that the record already holds, or the save
// is a 422, and the images that the text no longer holds are deleted once
// the save commits. Markdown keeps its images' URLs, so the attachments'
// disk serves public URLs.
type MarkdownEditor struct {
	field[*MarkdownEditor]
	textRules[*MarkdownEditor]

	toolbar   [][]schema.MarkdownEditorTool
	minHeight string
	maxHeight string
	upload    files.Upload
	problems  []error
}

// NewMarkdownEditor returns an editor of the text column of field, a
// pointer to a field of the probe that the resource's form function
// receives:
//
//	form.NewMarkdownEditor(&c.Body).MaxLength(10_000)
func NewMarkdownEditor[V Textual](field *V) *MarkdownEditor {
	e := &MarkdownEditor{toolbar: defaultMarkdownToolbar, upload: attachments(files.Storage{Disk: "public", Visibility: schema.FileVisibilityPublic})}
	e.field = newField(e, field)
	e.localeMap = isLocaleMap(reflect.TypeFor[V]())
	e.textRules = textRules[*MarkdownEditor]{self: e}

	return e
}

// Default sets the Markdown that the create page starts with.
func (e *MarkdownEditor) Default(markdown string) *MarkdownEditor {
	e.setDefault(markdown)

	return e
}

// ToolbarButtons sets the toolbar's buttons, in groups.
func (e *MarkdownEditor) ToolbarButtons(groups ...[]schema.MarkdownEditorTool) *MarkdownEditor {
	e.toolbar = groups

	return e
}

// WithoutToolbarButtons takes tools off the toolbar.
func (e *MarkdownEditor) WithoutToolbarButtons(tools ...schema.MarkdownEditorTool) *MarkdownEditor {
	var toolbar [][]schema.MarkdownEditorTool
	for _, group := range e.toolbar {
		kept := slices.DeleteFunc(slices.Clone(group), func(tool schema.MarkdownEditorTool) bool { return slices.Contains(tools, tool) })
		if len(kept) > 0 {
			toolbar = append(toolbar, kept)
		}
	}
	e.toolbar = toolbar

	return e
}

// MinHeight sets the editor's least height, a CSS length such as "16rem",
// which is 10rem unless set.
func (e *MarkdownEditor) MinHeight(height string) *MarkdownEditor {
	e.minHeight = height
	e.problems = append(e.problems, checkLength(height))

	return e
}

// MaxHeight sets the editor's greatest height, a CSS length such as
// "24rem", past which its text scrolls.
func (e *MarkdownEditor) MaxHeight(height string) *MarkdownEditor {
	e.maxHeight = height
	e.problems = append(e.problems, checkLength(height))

	return e
}

// FileAttachmentsAcceptedFileTypes takes only images of these MIME types,
// which the upload checks by the file's content.
func (e *MarkdownEditor) FileAttachmentsAcceptedFileTypes(types ...string) *MarkdownEditor {
	e.upload.Rules.AcceptedFileTypes = types

	return e
}

// FileAttachmentsMaxSize takes images of at most kilobytes kilobytes of
// 1,024 bytes.
func (e *MarkdownEditor) FileAttachmentsMaxSize(kilobytes int) *MarkdownEditor {
	e.upload.Rules.MaxSize = int64(kilobytes)

	return e
}

// FileAttachmentsDisk stores the attached images on the disk named disk,
// public unless set, whose URLs the Markdown keeps.
func (e *MarkdownEditor) FileAttachmentsDisk(disk string) *MarkdownEditor {
	e.upload.Storage.Disk = disk

	return e
}

// FileAttachmentsDirectory stores the attached images in directory of the
// disk, such as "comments".
func (e *MarkdownEditor) FileAttachmentsDirectory(directory string) *MarkdownEditor {
	e.upload.Directory = strings.Trim(directory, "/")

	return e
}

// WithoutDeletingFilesWithRecord keeps the attached images on their disk
// when their record is deleted for good, such as those of content that the
// application publishes elsewhere. Without it they go with the record, as
// [FileUpload.WithoutDeletingFilesWithRecord] tells.
func (e *MarkdownEditor) WithoutDeletingFilesWithRecord() *MarkdownEditor {
	e.upload.KeptWithoutRecord = true

	return e
}

func (e *MarkdownEditor) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	resolved, err := e.resolve(probe, append(e.lengthRules(), e.checks...)...)
	if err := errors.Join(append(append(slices.Clone(e.problems), e.invalid...), err)...); err != nil {
		return schema.Component{}, nil, err
	}
	editor := &schema.MarkdownEditor{
		FieldBase:      resolved.base,
		ToolbarButtons: e.toolbar,
		MinHeight:      optional.Of(e.minHeight),
		MaxHeight:      optional.Of(e.maxHeight),
		Nullable:       optional.Of(isNullable(resolved.field.Type)),
	}
	editor.MinLength, editor.MaxLength = e.lengths()
	input := resolved.input
	if slices.ContainsFunc(e.toolbar, func(group []schema.MarkdownEditorTool) bool {
		return slices.Contains(group, schema.MarkdownEditorToolAttachFiles)
	}) {
		editor.FileAttachmentsAcceptedFileTypes = e.upload.Rules.AcceptedFileTypes
		if e.upload.Rules.MaxSize > 0 {
			editor.FileAttachmentsMaxSize = new(int(e.upload.Rules.MaxSize))
		}
		input.Upload = new(e.upload)
		input.Content = &bind.Content{Format: richtext.FormatMarkdown}
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{MarkdownEditor: editor})

	return component, []bind.Input{input}, err
}
