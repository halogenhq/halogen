// Package admin holds the product cards of the Go edition's page "Lay out a
// table on every screen" (docs/go/tables/layout.md).
package admin

//#region tables/layout/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products lays the catalog out as cards of each product's photos, name,
// category and price, its SKU in a collapsed panel, up to three cards a
// line on a wide screen.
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
			return form.New(form.NewTextInput(&p.Name).Required())
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New().
				ColumnsLayout(
					table.NewImageColumn(&p.Images).
						Decorative().
						Disk("public").
						Stacked().
						Limit(3),
					table.NewSplit(
						table.NewStack(
							table.NewTextColumn(&p.Name).
								Weight(schema.FontWeightSemibold).
								Sortable().
								Searchable(),
							table.NewRelationshipTextColumn(&p.Category, "name").Label("Category"),
						),
						table.NewTextColumn(&p.Price).Money("USD").Sortable(),
					).From(schema.ContainerSizeXS),
					table.NewPanel(table.NewTextColumn(&p.SKU).Label("SKU")).Collapsed(),
				).
				ResponsiveContentGrid(
					schema.NewResponsive(1).
						From(schema.ContainerSize3XL, 2).
						From(schema.ContainerSize5XL, 3),
				)
		})
}

//#endregion tables/layout/2

//#region tables/layout/5

// StockTable shades every other row and tints the products that run low.
func StockTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		Striped().
		RecordColorFunc(func(product *models.Product) schema.Color {
			if product.Stock < 30 {
				return schema.ColorDanger
			}
			return ""
		})
}

//#endregion tables/layout/5

var panels = halogen.For[models.User]()
