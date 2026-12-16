// Package admin holds the products resource with its View page, of the Go
// edition's page "Infolists" (docs/go/infolists/index.md).
package admin

//#region infolists/index/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose View page shows a product's photos,
// status, category, price and stock.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			View:    policies.ViewProduct,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required())
		}).
		Infolist(func(p *models.Product) *entries.Infolist {
			return entries.New(
				entries.NewImageEntry(&p.Images).
					Alt("Photo of the product").
					Disk("public").
					Stacked().
					ColumnSpanFull(),
				entries.NewTextEntry(&p.Status).
					Badge().
					Labels(
						table.ValueLabel(models.ProductStatusDraft, "Draft"),
						table.ValueLabel(models.ProductStatusActive, "Active"),
						table.ValueLabel(models.ProductStatusArchived, "Archived"),
					).
					Colors(
						table.ValueColor(models.ProductStatusDraft, schema.ColorGray),
						table.ValueColor(models.ProductStatusActive, schema.ColorSuccess),
						table.ValueColor(models.ProductStatusArchived, schema.ColorWarning),
					),
				entries.NewRelationshipTextEntry(&p.Category, "name").Label("Category"),
				entries.NewTextEntry(&p.Price).Money("USD"),
				entries.NewTextEntry(&p.Stock).Numeric(0).Suffix(" units"),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion infolists/index/2

var panels = halogen.For[models.User]()
