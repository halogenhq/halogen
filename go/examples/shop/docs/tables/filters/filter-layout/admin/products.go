// Package admin holds the examples for "Lay out filters".
package admin

//#region tables/filters/filter-layout-1
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// ProductsTable puts the status and category in a popover.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name).Searchable()).
		Filters(
			table.NewSelectFilter(&p.Status).EnumOptions(models.ProductStatuses...),
			table.NewRelationshipSelectFilter(&p.Category, "name").Label("Category"),
		).FiltersLayout(schema.FiltersLayoutDropdown)
}

//#endregion tables/filters/filter-layout-1

//#region tables/filters/filter-layout-6

// Inventory separates the stock check from the catalog filters.
func Inventory(p *models.Product) *table.Table {
	return ProductsTable(p).Filters(
		table.NewTernaryFilter(&p.Featured),
		table.NewQueryFilter("low_stock").Label("Low stock").Toggle().
			QueryFunc(func(_ context.Context, q *model.Builder[models.Product], _ *models.User) *model.Builder[models.Product] {
				return q.WhereLt("stock", 10)
			}),
	).FiltersLayout(schema.FiltersLayoutModal).
		FiltersFormWidth(schema.Width2XL).
		FiltersFormSchema(
			table.NewFiltersGrid(3).Filters("status", "category", "featured"),
			table.NewFiltersSection("Inventory").Description("Reordered below 10 units.").
				Collapsible().Filters("low_stock"),
		)
}

//#endregion tables/filters/filter-layout-6
