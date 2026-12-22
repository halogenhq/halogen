// Package admin holds samples of the page "Editable Columns"
// (docs/tables/editable-columns.md).
package admin

//#region tables/editable-cells/toggle-column-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products lets admins feature a product on the home page.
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
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewToggleColumn(&p.Featured).Label("On the home page"),
			)
		})
}

//#endregion tables/editable-cells/toggle-column-1

var panels = halogen.For[models.User]()
