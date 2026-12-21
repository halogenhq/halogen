package admin

//#region actions/reference/built-in-actions-2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ProductActions copies a product into a draft variant, with a slug and a
// SKU of its own and none of the original's photos.
func ProductActions(products *halogen.Resource[models.Product, models.User]) *halogen.Resource[models.Product, models.User] {
	return products.RecordActions(action.NewActionGroup(
		action.NewEditAction(),
		action.NewReplicateAction().
			Label("Duplicate as a variant").
			ExcludedAttributes(func(p *models.Product) []any { return []any{&p.Images} }).
			MutateRecordDataFunc(func(data *form.FormData[models.Product], product *models.Product) {
				data.Set(&data.Record().Slug, product.Slug+"-variant")
				data.Set(&data.Record().SKU, product.SKU+"-V")
				data.Set(&data.Record().Status, models.ProductStatusDraft)
			}),
		action.NewDeleteAction(),
	))
}

//#endregion actions/reference/built-in-actions-2
