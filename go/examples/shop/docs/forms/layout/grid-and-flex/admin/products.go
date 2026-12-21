// Package admin holds the samples of the page "Grid, Flex and container
// sizes" (docs/forms/layout.md) that a panel's package holds.
package admin

//#region forms/layout/grid-and-flex-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products is the catalog, whose form lays a product's price, SKU and stock
// out in three columns once its section is wide enough.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).Required().Unique(),
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Required(),
				form.NewSection("Pricing & inventory").Schema(
					form.NewGrid().
						ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 3)).
						Schema(
							form.NewTextInput(&p.Price).Prefix("$").Required().MinValue(0),
							form.NewTextInput(&p.SKU).Required().MaxLength(32).Unique(),
							form.NewTextInput(&p.Stock).MinValue(0).Suffix("units"),
						),
				),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}

//#endregion forms/layout/grid-and-flex-1

//#region forms/layout/grid-and-flex-2

// NameAndSKUForm gives the name two of the grid's three columns once the
// container is wide enough, and the SKU the third.
func NameAndSKUForm(p *models.Product) *form.Form {
	return form.New(
		form.NewGrid().Columns(3).Schema(
			form.NewTextInput(&p.Name).ResponsiveColumnSpan(
				schema.NewResponsive(schema.NewColumnSpan(1)).From(schema.ContainerSize2XL, schema.NewColumnSpan(2)),
			),
			form.NewTextInput(&p.SKU),
		),
	)
}

//#endregion forms/layout/grid-and-flex-2

//#region forms/layout/grid-and-flex-4

// DetailsBesideStatusForm writes a product's details in a growing column,
// beside an aside that keeps its status and its category in view, once the
// container reaches 48rem.
func DetailsBesideStatusForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFlex().From(schema.ContainerSize3XL).Schema(
			form.NewGroup().Schema(
				form.NewSection("Details").Columns(2).Schema(
					form.NewTextInput(&p.Name).Required().MaxLength(255),
					form.NewTextInput(&p.Slug).Required().Unique(),
				),
			),
			form.NewGroup().WithoutGrow().Schema(
				form.NewSection("Status").Schema(form.NewToggle(&p.Featured)),
				form.NewSection("Organization").Schema(
					form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id").Required(),
				),
			),
		),
	)
}

//#endregion forms/layout/grid-and-flex-4

var panels = halogen.For[models.User]()
