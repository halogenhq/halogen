// Package admin holds the worded empty list of the page "Design the empty
// state" (docs/tables/layout.md).
package admin

//#region tables/layout/empty-state-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products says what an empty catalog waits for.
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
			return form.New(form.NewTextInput(&p.Name).Required())
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).
				EmptyStateHeading("No products in the catalog").
				EmptyStateDescription("Products show here once an admin adds them.").
				EmptyStateIcon(schema.IconPackageOpen)
		})
}

//#endregion tables/layout/empty-state-1

var panels = halogen.For[models.User]()
