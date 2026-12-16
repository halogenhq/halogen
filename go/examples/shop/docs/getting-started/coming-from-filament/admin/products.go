// Package admin holds the catalog for "Halogen for Filament developers".
package admin

//#region getting-started/coming-from-filament/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products lets admins choose which products appear on the home page.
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
				form.NewTextInput(&p.Slug).Required().Unique(),
				form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).Required().MinValue(0),
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Required(),
				form.NewToggle(&p.Featured),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Sortable().Searchable())
		})
}

//#endregion getting-started/coming-from-filament/1

var panels = halogen.For[models.User]()
