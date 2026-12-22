// Package admin holds the samples of the page "Rich Editor"
// (docs/forms/rich-editor.md) that change how a custom block looks in the
// editor.
package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/view"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ProductCard is the config of the page's product card.
type ProductCard struct {
	ProductID int64 `json:"product_id"`
}

//#region forms/rich-editor/block-preview

// ProductCardBlock shows the product's name alone in the editor.
var ProductCardBlock = form.NewCustomBlock("product-card", "Product card", productCardForm).
	Icon(schema.IconPackage).
	RenderFunc(renderProductCard).
	PreviewFunc(previewProductCard)

func previewProductCard(ctx context.Context, card *ProductCard) (string, error) {
	product, err := model.Find[models.Product](ctx, card.ProductID)
	if db.IsNotFound(err) {
		return "", nil
	}
	if err != nil {
		return "", err
	}
	html, err := view.Render(ctx, "blocks.product-card-preview", map[string]any{"Name": product.Name})

	return string(html), err
}

//#endregion forms/rich-editor/block-preview

func productCardForm(context.Context, *ProductCard) ([]form.Component, error) {
	return nil, nil
}

func renderProductCard(context.Context, *ProductCard) (string, error) {
	return "", nil
}
