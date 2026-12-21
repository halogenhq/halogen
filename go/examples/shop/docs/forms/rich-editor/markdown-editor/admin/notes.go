package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/rich-editor/markdown-editor-3

// NotesWithoutTablesForm keeps the default toolbar but its table and code
// block buttons.
func NotesWithoutTablesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewMarkdownEditor(&o.Notes).
			WithoutToolbarButtons(schema.MarkdownEditorToolTable, schema.MarkdownEditorToolCodeBlock),
	)
}

//#endregion forms/rich-editor/markdown-editor-3

//#region forms/rich-editor/markdown-editor-4

// SizedNotesForm starts the notes 8rem tall, and scrolls them past 24rem.
func SizedNotesForm(o *models.Order) *form.Form {
	return form.New(form.NewMarkdownEditor(&o.Notes).MinHeight("8rem").MaxHeight("24rem"))
}

//#endregion forms/rich-editor/markdown-editor-4

//#region forms/rich-editor/markdown-editor-5

// PhotographedNotesForm lets the team attach a photo of a damaged parcel to
// the notes.
func PhotographedNotesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewMarkdownEditor(&o.Notes).
			ToolbarButtons(
				[]schema.MarkdownEditorTool{schema.MarkdownEditorToolBold, schema.MarkdownEditorToolLink},
				[]schema.MarkdownEditorTool{schema.MarkdownEditorToolAttachFiles},
			).
			FileAttachmentsDirectory("orders/notes").
			FileAttachmentsAcceptedFileTypes("image/jpeg", "image/png").
			FileAttachmentsMaxSize(8_192),
	)
}

//#endregion forms/rich-editor/markdown-editor-5

//#region forms/rich-editor/markdown-editor-6

// GiftWrapNotesForm starts a new order's notes with its gift wrap.
func GiftWrapNotesForm(o *models.Order) *form.Form {
	return form.New(form.NewMarkdownEditor(&o.Notes).Default("**Gift wrap:** no"))
}

//#endregion forms/rich-editor/markdown-editor-6

//#region forms/rich-editor/markdown-editor-7

// TakenByNotesForm starts a new order's notes with who took it.
func TakenByNotesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewMarkdownEditor(&o.Notes).DefaultFunc(func(ctx context.Context) (string, error) {
			return "Taken by " + auth.User[models.User](ctx).Name + ".", nil
		}),
	)
}

//#endregion forms/rich-editor/markdown-editor-7
