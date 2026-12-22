package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/filter-layout-1

// InModal opens the filters in a modal.
func InModal(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutModal)
}

//#endregion tables/filters/filter-layout-1

//#region tables/filters/filter-layout-2

// OrdersTable puts the filters beside the orders.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutBeforeContentCollapsible)
}

//#endregion tables/filters/filter-layout-2

//#region tables/filters/filter-layout-3

// Deferred applies the filters above the table together.
func Deferred(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutAboveContent).DeferFilters()
}

//#endregion tables/filters/filter-layout-3

//#region tables/filters/without-deferred-filters

// Immediate applies each filter as it changes.
func Immediate(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
	).WithoutDeferredFilters()
}

//#endregion tables/filters/without-deferred-filters

//#region tables/filters/form-columns

// ThreeColumns lines the filters up in three columns.
func ThreeColumns(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutAboveContent).FiltersFormColumns(3)
}

//#endregion tables/filters/form-columns

//#region tables/filters/filter-layout-4

// Responsive adds columns as the space above the table grows.
func Responsive(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutAboveContent).ResponsiveFiltersFormColumns(schema.Responsive[int]{
		Default: new(1),
		At:      map[schema.ContainerSize]int{schema.ContainerSizeSM: 2, schema.ContainerSizeLG: 3},
	})
}

//#endregion tables/filters/filter-layout-4

//#region tables/filters/filter-layout-5

// Modal lets the filters scroll within the window.
func Modal(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	).FiltersLayout(schema.FiltersLayoutModal).
		FiltersFormWidth(schema.Width3XL).
		FiltersFormMaxHeight("70vh")
}

//#endregion tables/filters/filter-layout-5
