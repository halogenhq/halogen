// Package admin holds the samples of the page "Markdown Editor"
// (docs/forms/markdown-editor.md).
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// NotesForm writes the team's notes on an order.
func NotesForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/rich-editor/markdown-editor-1
		form.NewMarkdownEditor(&o.Notes),
		//#endregion forms/rich-editor/markdown-editor-1
	)
}

// ShortToolbarForm keeps the toolbar to emphasis, links and lists.
func ShortToolbarForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/rich-editor/markdown-editor-toolbar
		form.NewMarkdownEditor(&o.Notes).ToolbarButtons(
			[]schema.MarkdownEditorTool{
				schema.MarkdownEditorToolBold,
				schema.MarkdownEditorToolItalic,
				schema.MarkdownEditorToolLink,
			},
			[]schema.MarkdownEditorTool{
				schema.MarkdownEditorToolBulletList,
				schema.MarkdownEditorToolOrderedList,
			},
		),
		//#endregion forms/rich-editor/markdown-editor-toolbar
	)
}

// NotesWithoutTablesForm keeps the default toolbar but its table and code
// block buttons.
func NotesWithoutTablesForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/rich-editor/markdown-editor-3
		form.NewMarkdownEditor(&o.Notes).
			WithoutToolbarButtons(schema.MarkdownEditorToolTable, schema.MarkdownEditorToolCodeBlock),
		//#endregion forms/rich-editor/markdown-editor-3
	)
}

// SizedNotesForm starts the notes 8rem tall, and scrolls them past 24rem.
func SizedNotesForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/rich-editor/markdown-editor-4
		form.NewMarkdownEditor(&o.Notes).MinHeight("8rem").MaxHeight("24rem"),
		//#endregion forms/rich-editor/markdown-editor-4
	)
}

// ShortNotesForm takes notes of up to 5,000 characters.
func ShortNotesForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/rich-editor/markdown-editor-length
		form.NewMarkdownEditor(&o.Notes).MaxLength(5_000),
		//#endregion forms/rich-editor/markdown-editor-length
	)
}

// PhotographedNotesForm lets the team attach a photo of a damaged parcel to
// the notes.
func PhotographedNotesForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/rich-editor/markdown-editor-5
		form.NewMarkdownEditor(&o.Notes).ToolbarButtons(
			[]schema.MarkdownEditorTool{schema.MarkdownEditorToolBold, schema.MarkdownEditorToolLink},
			[]schema.MarkdownEditorTool{schema.MarkdownEditorToolAttachFiles},
		),
		//#endregion forms/rich-editor/markdown-editor-5
	)
}

// StoredPhotosForm says where the photos go, and which it takes.
func StoredPhotosForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/rich-editor/markdown-editor-images
		form.NewMarkdownEditor(&o.Notes).
			ToolbarButtons([]schema.MarkdownEditorTool{schema.MarkdownEditorToolBold, schema.MarkdownEditorToolAttachFiles}).
			FileAttachmentsDisk("s3").
			FileAttachmentsDirectory("orders/notes").
			FileAttachmentsAcceptedFileTypes("image/jpeg", "image/png").
			FileAttachmentsMaxSize(8_192).
			WithoutDeletingFilesWithRecord(),
		//#endregion forms/rich-editor/markdown-editor-images
	)
}

// GiftWrapNotesForm starts a new order's notes with its gift wrap.
func GiftWrapNotesForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/rich-editor/markdown-editor-6
		form.NewMarkdownEditor(&o.Notes).Default("**Gift wrap:** no"),
		//#endregion forms/rich-editor/markdown-editor-6
	)
}

// TakenByNotesForm starts a new order's notes with who took it.
func TakenByNotesForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/rich-editor/markdown-editor-7
		form.NewMarkdownEditor(&o.Notes).DefaultFunc(func(ctx context.Context) (string, error) {
			return "Taken by " + auth.User[models.User](ctx).Name + ".", nil
		}),
		//#endregion forms/rich-editor/markdown-editor-7
	)
}
