package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/rich-editor/11

// CardsForm lets the description suggest other products as cards.
func CardsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRichEditor(&p.Description).
			ToolbarButtons(
				[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
				[]schema.RichEditorTool{schema.RichEditorToolCustomBlocks},
			).
			CustomBlock(ProductCardBlock),
	)
}

//#endregion forms/rich-editor/11

// DescriptionInfolist shows the description with its cards.
func DescriptionInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region forms/rich-editor/block-entry
		entries.NewTextEntry(&p.Description).
			HTML().
			CustomBlock(ProductCardBlock),
		//#endregion forms/rich-editor/block-entry
	)
}
