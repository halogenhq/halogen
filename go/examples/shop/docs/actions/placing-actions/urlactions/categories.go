package admin

//#region actions/placing-actions/url-actions-3
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// AddProduct starts a product on the category in products, the panel's
// products resource, for the users who may create one.
func AddProduct(products *halogen.Resource[models.Product, models.User]) *action.URLAction[models.Category] {
	return action.NewURLAction[models.Category]("Add product").
		Icon(schema.IconPlus).
		URLFunc(func(ctx context.Context, category *models.Category) (string, error) {
			return products.CreateURL(ctx, func(data *form.FormData[models.Product]) {
				data.Set(&data.Record().CategoryID, category.ID)
			})
		}).
		VisibleFor(policies.CreateProduct)
}

//#endregion actions/placing-actions/url-actions-3
