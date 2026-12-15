package admin

//#region actions/bulk-actions/5
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// CopyCategoryToSelected files the selected products alongside one product.
type CopyCategoryToSelected struct{}

// Selection holds the slugs of the selected products.
type Selection struct {
	Products []string `json:"products"`
}

// Definition receives route keys from the products table.
func (CopyCategoryToSelected) Definition(d *action.Definition[models.Product, Selection]) *action.Definition[models.Product, Selection] {
	return d.Label("Copy category to selected").Icon(schema.IconFolderInput).RequiresConfirmation().
		AccessSelectedRecords(func(in *Selection) *[]string { return &in.Products })
}

// Authorize checks access to the source product.
func (CopyCategoryToSelected) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle checks each destination before copying the category.
func (CopyCategoryToSelected) Handle(ctx context.Context, p *models.Product, user *models.User, in Selection) (*action.Result, error) {
	products, err := model.Query[models.Product]().WhereIn("slug", in.Products).Get(ctx)
	if err != nil {
		return nil, err
	}
	copied := 0
	for i := range products {
		other := &products[i]
		if other.ID == p.ID || policies.UpdateProduct(other)(ctx, user) != nil {
			continue
		}
		if err := model.Update(ctx, other, db.Values{"category_id": p.CategoryID}); err != nil {
			return nil, err
		}
		copied++
	}
	return action.Success(fmt.Sprintf("Products recategorized: %d.", copied)), nil
}

//#endregion actions/bulk-actions/5
