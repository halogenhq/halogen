// Package admin holds the products that export their table of the Go edition's page "Export records"
// (docs/go/resources/exports.md).
package admin

//#region resources/exports/1
import (
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose list downloads as the table shows it.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Export(func(*models.Product) *export.Exporter { return export.New() }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Description(&p.SKU).Searchable(),
				table.NewRelationshipTextColumn(&p.Category, "name").Label("Category"),
				table.NewTextColumn(&p.Price).Money("USD").Sortable(),
				table.NewTextColumn(&p.Stock).Numeric(0).Sortable(),
			)
		})
}

//#endregion resources/exports/1
