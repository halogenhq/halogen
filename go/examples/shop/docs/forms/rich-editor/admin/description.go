// Package admin holds the samples of the page "Rich Editor"
// (docs/forms/rich-editor.md) that a panel's package holds.
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ShortToolbarForm keeps the description's toolbar to emphasis, links and
// lists.
func ShortToolbarForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/3
		form.NewRichEditor(&p.Description).ToolbarButtons(
			[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
			[]schema.RichEditorTool{schema.RichEditorToolBulletList, schema.RichEditorToolOrderedList},
		),
		//#endregion forms/rich-editor/3
	)
}

// MenusForm puts the headings and the alignments under a menu each.
func MenusForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/4
		form.NewRichEditor(&p.Description).ToolbarItems(
			[]form.ToolbarItem{form.Tool(schema.RichEditorToolBold), form.Tool(schema.RichEditorToolItalic)},
			[]form.ToolbarItem{
				form.NewToolbarButtonGroup("Heading", schema.RichEditorToolH2, schema.RichEditorToolH3).
					Icon(schema.IconType).
					TextualButtons(),
				form.NewToolbarButtonGroup("Alignment",
					schema.RichEditorToolAlignStart,
					schema.RichEditorToolAlignCenter,
					schema.RichEditorToolAlignEnd,
				),
			},
		),
		//#endregion forms/rich-editor/4
	)
}

// PlainScriptForm keeps the default toolbar without subscript and
// superscript.
func PlainScriptForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/5
		form.NewRichEditor(&p.Description).
			WithoutToolbarButtons(schema.RichEditorToolSubscript, schema.RichEditorToolSuperscript),
		//#endregion forms/rich-editor/5
	)
}

// ScrollingToolbarForm lets the toolbar scroll away with the text.
func ScrollingToolbarForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/without-sticky-toolbar
		form.NewRichEditor(&p.Description).WithoutStickyToolbar(),
		//#endregion forms/rich-editor/without-sticky-toolbar
	)
}

// LimitedForm counts the characters of the description.
func LimitedForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/max-length
		form.NewRichEditor(&p.Description).
			MaxLength(300).
			BelowContent(form.NewCharacterCountSlot()),
		//#endregion forms/rich-editor/max-length
	)
}

// TableToolsForm offers row commands beside the cursor in a table of the
// description.
func TableToolsForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/6
		form.NewRichEditor(&p.Description).
			ToolbarButtons(
				[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic},
				[]schema.RichEditorTool{schema.RichEditorToolTable},
			).
			FloatingToolbar(form.RichEditorNodeTable,
				schema.RichEditorToolTableAddRowAfter,
				schema.RichEditorToolTableDeleteRow,
				schema.RichEditorToolTableToggleHeaderRow,
			),
		//#endregion forms/rich-editor/6
	)
}

// BrandColorsForm colors the description's text in the store's two colors.
func BrandColorsForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/7
		form.NewRichEditor(&p.Description).
			ToolbarButtons([]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolTextColor}).
			TextColors(
				richcontent.NewTextColor("brand", "Brand", "#3654d5").Dark("#9aaef5"),
				richcontent.NewTextColor("sale", "Sale", "#dc2626").Dark("#f87171"),
			),
		//#endregion forms/rich-editor/7
	)
}

// SizedDescriptionForm starts the description 16rem tall, and scrolls it
// past 40rem.
func SizedDescriptionForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/8
		form.NewRichEditor(&p.Description).MinHeight("16rem").MaxHeight("40rem"),
		//#endregion forms/rich-editor/8
	)
}

// TextMessageLinksForm lets the description link to a text message.
func TextMessageLinksForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/link-protocols
		form.NewRichEditor(&p.Description).LinkProtocols("sms"),
		//#endregion forms/rich-editor/link-protocols
	)
}

// StoredImagesForm keeps the description's images in a public bucket.
func StoredImagesForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/9
		form.NewRichEditor(&p.Description).
			FileAttachmentsDisk("s3").
			FileAttachmentsDirectory("products/descriptions").
			FileAttachmentsVisibility(schema.FileVisibilityPublic),
		//#endregion forms/rich-editor/9
	)
}

// SmallImagesForm takes JPEG and PNG images of up to 4 MB.
func SmallImagesForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/attachment-limits
		form.NewRichEditor(&p.Description).
			FileAttachmentsAcceptedFileTypes("image/jpeg", "image/png").
			FileAttachmentsMaxSize(4_096),
		//#endregion forms/rich-editor/attachment-limits
	)
}

// ResizableImagesForm lets the team resize the images in the text.
func ResizableImagesForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/resizable-images
		form.NewRichEditor(&p.Description).ResizableImages(),
		//#endregion forms/rich-editor/resizable-images
	)
}

// KeptImagesForm keeps the images once their product is deleted.
func KeptImagesForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/without-deleting-files
		form.NewRichEditor(&p.Description).WithoutDeletingFilesWithRecord(),
		//#endregion forms/rich-editor/without-deleting-files
	)
}

// MentionsForm lets the team mention a product in an order's notes, found
// by its name or its SKU.
func MentionsForm(o *models.Order) *form.Form {
	return form.New(
		//#region forms/rich-editor/12
		form.NewRichEditor(&o.Notes).Mentions(func(p *models.Product) *string { return &p.Name }, func(p *models.Product) []any { return []any{&p.Name, &p.SKU} }),
		//#endregion forms/rich-editor/12
	)
}

// SharedDescriptionForm lets the team write a description together.
func SharedDescriptionForm(p *models.Product) *form.Form {
	return form.New(
		//#region forms/rich-editor/15
		form.NewRichEditor(&p.Description).Collaborative(),
		//#endregion forms/rich-editor/15
	)
}
