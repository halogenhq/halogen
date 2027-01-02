package admin

//#region actions/bulk-actions/change-a-field
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ChangeCategory moves the selected products to one category.
type ChangeCategory struct{}

// ChangeCategoryInput is the category that the products move to.
type ChangeCategoryInput struct {
	CategoryID int64            `json:"category_id"`
	Category   *models.Category `json:"category,omitzero" model:"belongs_to"`
}

// Definition asks for the category.
func (ChangeCategory) Definition(d *action.Definition[models.Product, ChangeCategoryInput]) *action.Definition[models.Product, ChangeCategoryInput] {
	return d.Icon(schema.IconFolderInput).
		Schema(func(in *ChangeCategoryInput) []form.Component {
			return []form.Component{
				form.NewSelect(&in.CategoryID).
					Relationship(&in.Category, &in.Category.Name).
					Label("Category").
					Searchable().
					Required(),
			}
		}).
		DeselectRecordsAfterCompletion()
}

// Authorize checks the catalog policy for each product.
func (ChangeCategory) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle moves one product.
func (ChangeCategory) Handle(ctx context.Context, p *models.Product, _ *models.User, in ChangeCategoryInput) error {
	return model.Update(ctx, p, db.Values{"category_id": in.CategoryID})
}

//#endregion actions/bulk-actions/change-a-field
