// Package admin holds the products that export a workbook of the page "Exporting" (docs/resources/exporting.md).
package admin

import (
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/export/xlsx"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose list downloads as an Excel workbook unless
// the user picks CSV.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		//#region resources/exports/3
		Export(func(*models.Product) *export.Exporter {
			return export.New().Formats(xlsx.Workbook{}, export.CSV{})
		}).
		//#endregion resources/exports/3
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}
