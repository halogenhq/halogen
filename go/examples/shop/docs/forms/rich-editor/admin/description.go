package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/rich-editor/3

// ShortToolbarForm keeps the description's toolbar to emphasis, links and
// lists.
func ShortToolbarForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRichEditor(&p.Description).ToolbarButtons(
			[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
			[]schema.RichEditorTool{schema.RichEditorToolBulletList, schema.RichEditorToolOrderedList},
		),
	)
}

//#endregion forms/rich-editor/3

//#region forms/rich-editor/4

// HeadingMenuForm puts the description's two heading levels under one
// Heading menu.
func HeadingMenuForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRichEditor(&p.Description).ToolbarItems(
			[]form.ToolbarItem{form.Tool(schema.RichEditorToolBold), form.Tool(schema.RichEditorToolItalic)},
			[]form.ToolbarItem{
				form.NewToolbarButtonGroup("Heading", schema.RichEditorToolH2, schema.RichEditorToolH3).TextualButtons(),
			},
		),
	)
}

//#endregion forms/rich-editor/4

//#region forms/rich-editor/5

// PlainScriptForm keeps the default toolbar without subscript and
// superscript.
func PlainScriptForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRichEditor(&p.Description).
			WithoutToolbarButtons(schema.RichEditorToolSubscript, schema.RichEditorToolSuperscript),
	)
}

//#endregion forms/rich-editor/5

//#region forms/rich-editor/6

// TableToolsForm offers row commands beside the cursor in a table of the
// description.
func TableToolsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRichEditor(&p.Description).FloatingToolbar(form.RichEditorNodeTable,
			schema.RichEditorToolTableAddRowAfter,
			schema.RichEditorToolTableDeleteRow,
			schema.RichEditorToolTableToggleHeaderRow,
		),
	)
}

//#endregion forms/rich-editor/6

//#region forms/rich-editor/7

// BrandColorsForm colors the description's text in the store's two colors.
func BrandColorsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRichEditor(&p.Description).
			ToolbarButtons([]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolTextColor}).
			TextColors(
				richcontent.NewTextColor("brand", "Brand", "#3654d5").Dark("#9aaef5"),
				richcontent.NewTextColor("sale", "Sale", "#dc2626").Dark("#f87171"),
			),
	)
}

//#endregion forms/rich-editor/7

//#region forms/rich-editor/8

// SizedDescriptionForm starts the description 16rem tall, and scrolls it
// past 40rem.
func SizedDescriptionForm(p *models.Product) *form.Form {
	return form.New(form.NewRichEditor(&p.Description).MinHeight("16rem").MaxHeight("40rem"))
}

//#endregion forms/rich-editor/8

//#region forms/rich-editor/9

// PhotographedDescriptionForm stores the description's images on the
// public disk, for the store's product page.
func PhotographedDescriptionForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRichEditor(&p.Description).
			FileAttachmentsDisk("public").
			FileAttachmentsDirectory("products/descriptions").
			FileAttachmentsVisibility(schema.FileVisibilityPublic).
			FileAttachmentsAcceptedFileTypes("image/jpeg", "image/png", "image/webp").
			FileAttachmentsMaxSize(4_096).
			ResizableImages(),
	)
}

//#endregion forms/rich-editor/9

//#region forms/rich-editor/12

// MentionsForm lets the team mention a product in an order's notes, found
// by its name or its SKU.
func MentionsForm(o *models.Order) *form.Form {
	return form.New(form.NewRichEditor(&o.Notes).Mentions[models.Product]("name", "name", "sku"))
}

//#endregion forms/rich-editor/12

//#region forms/rich-editor/15

// SharedDescriptionForm lets the team write a description together.
func SharedDescriptionForm(p *models.Product) *form.Form {
	return form.New(form.NewRichEditor(&p.Description).Collaborative())
}

//#endregion forms/rich-editor/15
