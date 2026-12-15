// Package admin holds the products resource of the Go edition's page "Build
// your first resource" (docs/go/getting-started/quickstart.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/docs/getting-started/quickstart/models"
	"shop/docs/getting-started/quickstart/policies"
)

//#region getting-started/quickstart/6

// Products is the catalog: a list that searches the products by name and
// sorts them, and the form that writes them.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		NavigationIcon(schema.IconPackage).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Description(&p.SKU).Sortable().Searchable(),
				table.NewTextColumn(&p.Price).Money("USD").Sortable(),
				table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
			)
		})
}

//#endregion getting-started/quickstart/6
