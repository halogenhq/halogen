package admin

//#region forms/rich-editor/10
import (
	"context"
	"strconv"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/view"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ProductCard is a card that suggests another product of the catalog,
// which the content stores as the product's key.
type ProductCard struct {
	ProductID int64 `json:"product_id"`
}

// ProductCardBlock inserts a ProductCard from the custom blocks tool.
var ProductCardBlock = form.NewCustomBlock("product-card", "Product card", productCardForm).
	Icon(schema.IconPackage).
	RenderFunc(renderProductCard)

func productCardForm(ctx context.Context, card *ProductCard) ([]form.Component, error) {
	active, err := model.Query[models.Product]().
		WhereEq("status", models.ProductStatusActive).
		OrderBy("name").
		Get(ctx)
	if err != nil {
		return nil, err
	}
	options := make([]schema.SelectOption, 0, len(active))
	for _, product := range active {
		options = append(options, schema.SelectOption{Value: strconv.FormatInt(product.ID, 10), Label: product.Name})
	}

	return []form.Component{
		form.NewSelect(&card.ProductID).Label("Product").Options(options...).Searchable().Required(),
	}, nil
}

// A deleted product leaves nothing in the description.
func renderProductCard(ctx context.Context, card *ProductCard) (string, error) {
	product, err := model.Find[models.Product](ctx, card.ProductID)
	if db.IsNotFound(err) {
		return "", nil
	}
	if err != nil {
		return "", err
	}
	html, err := view.Render(ctx, "blocks.product-card", map[string]any{
		"Name":  product.Name,
		"Price": product.Price.String(),
	})

	return string(html), err
}

//#endregion forms/rich-editor/10
