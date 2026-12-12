// Package admin holds the samples for "Group rows".
package admin

//#region tables/grouping/1
import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersTable groups orders by their stage or the day the customer ordered.
func OrdersTable(o *models.Order) *table.Table {
	var labels []schema.ValueLabel
	for _, status := range models.OrderStatuses {
		labels = append(labels, table.ValueLabel(status, status.Label()))
	}
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime().Sortable(),
	).Groups(
		table.NewGroup(&o.Status).Labels(labels...).Collapsible(),
		table.NewDateGroup(&o.PlacedAt).Label("Day placed").Descending(),
	)
}

//#endregion tables/grouping/1

//#region tables/grouping/3

// ByDay opens with the most recent day first.
func ByDay(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.PlacedAt).DateTime(),
	).DefaultGroup(table.NewDateGroup(&o.PlacedAt).Label("Day placed").Descending())
}

//#endregion tables/grouping/3
