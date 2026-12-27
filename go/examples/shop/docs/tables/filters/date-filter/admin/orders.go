// Package admin holds the date filter's samples of the page "Filters"
// (docs/tables/filters.md).
package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/date-filter-1

// PlacedDays narrows the orders to a range of days they were placed in.
func PlacedDays(o *models.Order) *table.DateFilter {
	return table.NewDateFilter(&o.PlacedAt).Label("Placed")
}

//#endregion tables/filters/date-filter-1

//#region tables/filters/date-filter-5

// PlacedFilter narrows the orders to a range of minutes they were placed in.
func PlacedFilter(o *models.Order) *table.DateFilter {
	return table.NewDateFilter(&o.PlacedAt).Label("Placed").Time()
}

//#endregion tables/filters/date-filter-5

//#region tables/filters/date-filter-default

// OpenOnLastWeek opens the list on the orders of the last seven days.
func OpenOnLastWeek(o *models.Order) *table.DateFilter {
	return table.NewDateFilter(&o.PlacedAt).Label("Placed").Default(schema.DateRangeLast7Days)
}

//#endregion tables/filters/date-filter-default
