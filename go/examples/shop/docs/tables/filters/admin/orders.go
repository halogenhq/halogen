// Package admin holds the first samples of the page "Filters"
// (docs/tables/filters.md).
package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

//#region tables/filters/promoted

// StatusInReach puts the status beside the search.
func StatusInReach(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...).Promoted(),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	)
}

//#endregion tables/filters/promoted

//#region tables/filters/always-visible

// StatusFirst keeps the status in view and offers the other filters on request.
func StatusFirst(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...).AlwaysVisible(),
		table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		table.NewTernaryFilter(&o.ShippedAt).Label("Shipped"),
	)
}

//#endregion tables/filters/always-visible

//#region tables/filters/name

// ShippedTwice filters one column in two ways.
func ShippedTwice(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).Filters(
		table.NewTernaryFilter(&o.ShippedAt).Name("shipped").Label("Shipped"),
		table.NewDateFilter(&o.ShippedAt).Label("Shipped on"),
	)
}

//#endregion tables/filters/name

//#region tables/filters/visible-for

// CostFilter lets an admin find the products whose cost is missing.
func CostFilter(p *models.Product) *table.TernaryFilter {
	return table.NewTernaryFilter(&p.Cost).
		Label("Has a cost").
		VisibleFor(policies.ViewProductCost)
}

//#endregion tables/filters/visible-for
