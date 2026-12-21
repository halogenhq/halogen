package admin

//#region tables/filters/filter-layout-2
import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersTable puts filters beside the orders.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).Searchable()).
		Filters(
			table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...).Multiple(),
			table.NewRelationshipSelectFilter(&o.Customer, "name").Searchable(),
			table.NewDateFilter(&o.PlacedAt).Label("Placed"),
			table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
		).FiltersLayout(schema.FiltersLayoutBeforeContentCollapsible)
}

//#endregion tables/filters/filter-layout-2

//#region tables/filters/filter-layout-3

// Deferred applies the filters above the table together.
func Deferred(o *models.Order) *table.Table {
	return OrdersTable(o).FiltersLayout(schema.FiltersLayoutAboveContent).DeferFilters()
}

//#endregion tables/filters/filter-layout-3

//#region tables/filters/filter-layout-4

// Responsive uses the width available above the table.
func Responsive(o *models.Order) *table.Table {
	return Deferred(o).ResponsiveFiltersFormColumns(schema.Responsive[int]{
		Default: new(1),
		At:      map[schema.ContainerSize]int{schema.ContainerSizeSM: 2, schema.ContainerSizeLG: 4},
	})
}

//#endregion tables/filters/filter-layout-4

//#region tables/filters/filter-layout-5

// Modal lets the filters scroll within the window.
func Modal(o *models.Order) *table.Table {
	return OrdersTable(o).FiltersLayout(schema.FiltersLayoutModal).
		FiltersFormWidth(schema.Width3XL).
		FiltersFormMaxHeight("70vh")
}

//#endregion tables/filters/filter-layout-5
