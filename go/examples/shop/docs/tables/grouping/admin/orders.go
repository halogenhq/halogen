// Package admin holds the samples of the page "Grouping"
// (docs/tables/grouping.md).
package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/grouping/1

// OrdersTable groups the orders by status or country.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Groups(table.NewGroup(&o.Status), table.NewGroup(&o.ShippingCountry))
}

//#endregion tables/grouping/1

//#region tables/grouping/label

// ByDestination names the group in the team's words.
func ByDestination(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Groups(table.NewGroup(&o.ShippingCountry).Label("Destination"))
}

//#endregion tables/grouping/label

//#region tables/grouping/labels

// ByStage titles each status and puts the packing first.
func ByStage(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Groups(table.NewGroup(&o.Status).Labels(
		table.ValueLabel(models.OrderStatusProcessing, "Being packed"),
		table.ValueLabel(models.OrderStatusPending, "Waiting for payment"),
		table.ValueLabel(models.OrderStatusShipped, "With the carrier"),
	))
}

//#endregion tables/grouping/labels

//#region tables/grouping/3

// ByDay puts the most recent day first.
func ByDay(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Groups(table.NewDateGroup(&o.PlacedAt).Label("Day placed").Descending())
}

//#endregion tables/grouping/3

//#region tables/grouping/default

// OpenByCountry opens the list in its groups.
func OpenByCountry(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).DefaultGroup(table.NewGroup(&o.ShippingCountry))
}

//#endregion tables/grouping/default

//#region tables/grouping/collapsible

// Folding lets the team close a country.
func Folding(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).Groups(table.NewGroup(&o.ShippingCountry).Collapsible())
}

//#endregion tables/grouping/collapsible

//#region tables/grouping/collapsed

// Folded opens the list on its countries alone.
func Folded(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).Money("USD"),
	).DefaultGroup(table.NewGroup(&o.ShippingCountry).Collapsed())
}

//#endregion tables/grouping/collapsed
