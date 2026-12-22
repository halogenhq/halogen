// Package admin holds the product cards of the page "Layout"
// (docs/tables/layout.md).
package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/layout/split

// PricedCards puts each product's price beside its name.
func PricedCards(p *models.Product) *table.Table {
	return table.New().ColumnsLayout(
		table.NewSplit(
			table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold).Grow(),
			table.NewTextColumn(&p.Price).Money("USD"),
		).From(schema.ContainerSizeXS),
	)
}

//#endregion tables/layout/split

//#region tables/layout/stack

// StackedCards puts the SKU under the name and the stock under the price.
func StackedCards(p *models.Product) *table.Table {
	return table.New().ColumnsLayout(
		table.NewSplit(
			table.NewStack(
				table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold),
				table.NewTextColumn(&p.SKU).Label("SKU"),
			),
			table.NewStack(
				table.NewTextColumn(&p.Price).Money("USD"),
				table.NewTextColumn(&p.Stock).Suffix(" units"),
			).Alignment(schema.AlignmentEnd),
		),
	)
}

//#endregion tables/layout/stack

//#region tables/layout/panel

// DetailCards keeps the SKU and the stock in a collapsed panel.
func DetailCards(p *models.Product) *table.Table {
	return table.New().ColumnsLayout(
		table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold),
		table.NewPanel(
			table.NewTextColumn(&p.SKU).Label("SKU"),
			table.NewTextColumn(&p.Stock).Suffix(" units"),
		).Collapsed(),
	)
}

//#endregion tables/layout/panel

//#region tables/layout/content-grid

// CatalogGrid sets two products beside each other.
func CatalogGrid(p *models.Product) *table.Table {
	return table.New().
		ColumnsLayout(
			table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold),
			table.NewTextColumn(&p.Price).Money("USD"),
		).
		ContentGrid(2)
}

//#endregion tables/layout/content-grid

//#region tables/layout/responsive-content-grid

// ResponsiveCatalog sets up to three products beside each other.
func ResponsiveCatalog(p *models.Product) *table.Table {
	return table.New().
		ColumnsLayout(
			table.NewTextColumn(&p.Name).Weight(schema.FontWeightSemibold),
			table.NewTextColumn(&p.Price).Money("USD"),
		).
		ResponsiveContentGrid(
			schema.NewResponsive(1).
				From(schema.ContainerSizeMD, 2).
				From(schema.ContainerSizeXL, 3),
		)
}

//#endregion tables/layout/responsive-content-grid
