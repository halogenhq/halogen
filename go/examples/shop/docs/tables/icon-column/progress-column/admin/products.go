// Package admin holds the samples of the page "ProgressColumn"
// (docs/tables/progress-column.md) that a panel's package holds.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products shows stock against a shelf capacity of 100 units.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				//#region tables/icon-column/progress-column-1
				table.NewProgressColumn(&p.Stock).MaxValue(100).Sortable(),
				//#endregion tables/icon-column/progress-column-1
			)
		})
}

var panels = halogen.For[models.User]()
