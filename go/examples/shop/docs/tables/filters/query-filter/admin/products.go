// Package admin holds the samples of the page "QueryFilter"
// (docs/tables/filters.md) that a panel's package holds.
package admin

//#region tables/filters/query-filter-1
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the shop's catalog, which the team narrows to the products to
// reorder.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable()).
				Filters(
					// The products to reorder, below 10 units.
					table.NewQueryFilter("low_stock").
						Label("Low stock").
						Toggle().
						QueryFunc(func(_ context.Context, query *model.Builder[models.Product], _ *models.User) *model.Builder[models.Product] {
							return query.WhereLt("stock", 10)
						}),
				)
		})
}

//#endregion tables/filters/query-filter-1

var panels = halogen.For[models.User]()
