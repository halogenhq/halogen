// Package admin holds the sample of the Go edition's page "RichEditor"
// (docs/go/forms/rich-editor.md) that inserts a custom block from the
// toolbar.
package admin

import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ProductCard is the config of the page's product card.
type ProductCard struct {
	ProductID int64 `json:"product_id"`
}

// ProductCardBlock stands for the page's product card, whose form and HTML
// the toolbar doesn't show.
var ProductCardBlock = form.NewCustomBlock("product-card", "Product card", func(context.Context, *ProductCard) ([]form.Component, error) {
	return nil, nil
})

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
