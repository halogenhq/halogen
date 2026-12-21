// Package admin holds the samples of the page "Filter basics"
// (docs/tables/filters.md) that a panel's package holds.
package admin

//#region tables/filters/1
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersTable lists the orders, opening on those still to ship, which the
// team narrows by status, by whether they shipped and by the day placed.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).Searchable()).
		Filters(
			table.NewSelectFilter(&o.Status).
				EnumOptions(models.OrderStatuses...).
				Multiple().
				Default([]models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing}).
				AlwaysVisible(),
			table.NewTernaryFilter(&o.ShippedAt).
				Name("shipped").
				Label("Shipped"),
			table.NewDateFilter(&o.PlacedAt).Label("Placed"),
		)
}

//#endregion tables/filters/1
