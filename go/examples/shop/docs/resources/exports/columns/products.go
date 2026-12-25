// Package admin holds the products whose export lays out its own columns of the
// page "Exporting" (docs/resources/exporting.md).
package admin

import (
	"context"
	"strings"

	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose file holds more than the list shows.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		//#region resources/exports/2
		Export(func(p *models.Product) *export.Exporter {
			return export.New(
				export.NewColumn(&p.SKU).Label("SKU"),
				export.NewColumn(&p.Category.Name).Label("Category"),
				export.NewColumn(&p.Price).Prefix("$"),
				export.NewColumn(&p.Status).StateFunc(func(_ context.Context, p *models.Product) any {
					return strings.ToUpper(p.Status.Label())
				}),
				export.NewRelationshipColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name }).Label("Tags").Separator("; "),
				export.NewColumn(&p.Description).Limit(200),
			)
		}).
		//#endregion resources/exports/2
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}
