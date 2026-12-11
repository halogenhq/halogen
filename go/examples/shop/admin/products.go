package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

//#region getting-started/quickstart/6

// Products is the catalog's products: a list that searches and sorts them,
// and the form that names them, which an admin alone saves.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).Required().MaxLength(255),
				form.NewTextInput(&p.SKU).Label("SKU").Required().MaxLength(32),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable().Sortable(),
				table.NewTextColumn(&p.SKU).Label("SKU").Searchable(),
				table.NewTextColumn(&p.Price).Sortable(),
				table.NewTextColumn(&p.Stock).Sortable(),
				table.NewTextColumn(&p.Status).Sortable(),
			)
		})
}

//#endregion getting-started/quickstart/6
