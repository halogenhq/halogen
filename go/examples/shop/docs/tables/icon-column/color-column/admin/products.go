// Package admin holds the sample of the page "ColorColumn"
// (docs/tables/icon-column.md) that a panel's package holds.
package admin

//#region tables/icon-column/color-column-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products lists the products with swatches of the colors each comes in.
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
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewColorColumn(&p.Colors).
					Label("Comes in").
					Copyable().
					Wrap(),
			)
		})
}

//#endregion tables/icon-column/color-column-1

var panels = halogen.For[models.User]()
