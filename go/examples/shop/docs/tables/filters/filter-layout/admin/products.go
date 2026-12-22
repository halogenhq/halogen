// Package admin holds the layout samples of the page "Filters"
// (docs/tables/filters.md).
package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/filter-layout-6

// Inventory gathers the store page's filters in a section.
func Inventory(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).Filters(
		table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...),
		table.NewTernaryFilter(&p.Featured),
		table.NewTernaryFilter(&p.SalePrice).Label("On sale"),
		table.NewTernaryFilter(&p.Manual).Label("Has a manual"),
	).FiltersLayout(schema.FiltersLayoutModal).FiltersFormSchema(
		table.NewFiltersGrid(2).Filters("status", "featured"),
		table.NewFiltersSection("Store page").
			Description("What customers see beside the photos.").
			Columns(2).
			Collapsible().
			Filters("sale_price", "manual"),
	)
}

//#endregion tables/filters/filter-layout-6
