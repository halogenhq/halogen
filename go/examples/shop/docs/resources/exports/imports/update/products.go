// Package admin holds the products that a supplier's price list updates of the
// page "Importing" (docs/resources/importing.md).
package admin

import (
	"strings"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose prices and stock a supplier's list updates.
// The supplier writes 1.299,50 for 1,299.50.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		//#region resources/exports/imports-2
		Import(func(p *models.Product) *imports.Importer {
			return imports.New(
				imports.NewColumn(&p.SKU).Label("SKU").RequiredMapping().Guess("Item number"),
				imports.NewColumn(&p.Price).CastFunc(func(cell string) string {
					return strings.ReplaceAll(strings.ReplaceAll(cell, ".", ""), ",", ".")
				}),
				imports.NewColumn(&p.Stock).Guess("Available", "Qty").IgnoreBlankState(),
			).
				ResolveRecord(&p.SKU).
				UpdateOnly().
				HeaderOffset(2)
		}).
		//#endregion resources/exports/imports-2
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.SKU).Required().MaxLength(32).Unique(),
				form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&p.Stock).MinValue(0),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}
