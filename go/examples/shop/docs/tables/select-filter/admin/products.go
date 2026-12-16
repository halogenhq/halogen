// Package admin holds the samples of the Go edition's page "SelectFilter"
// (docs/go/tables/select-filter.md).
package admin

//#region tables/select-filter/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products filters the catalog by one or several statuses and by category.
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
			return table.New(table.NewTextColumn(&p.Name).Searchable()).
				Filters(
					table.NewSelectFilter(&p.Status).
						EnumOptions(models.ProductStatuses...).
						Multiple().
						Placeholder("Any status"),
					table.NewRelationshipSelectFilter(&p.Category, "name").
						Label("Category"),
				)
		})
}

//#endregion tables/select-filter/1

var panels = halogen.For[models.User]()
