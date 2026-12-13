package admin

//#region actions/url-actions/3
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// AddProduct starts a product on the category in products, the panel's
// products resource, for the users who may create one.
func AddProduct(products *halogen.Resource[models.Product, models.User]) *action.URLAction[models.Category] {
	return action.NewURLAction[models.Category]("Add product").
		Icon("plus").
		URLFunc(func(ctx context.Context, category *models.Category) (string, error) {
			return products.CreateURL(ctx, func(data *halogen.FormData[models.Product]) {
				data.Set(&data.Record().CategoryID, category.ID)
			})
		}).
		VisibleFor(policies.CreateProduct)
}

//#endregion actions/url-actions/3
