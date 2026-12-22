package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrdersPerMonthInfolist draws how a customer's orders come in.
func OrdersPerMonthInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/sparkline-entry-1
		entries.NewSparklineEntry(&c.Orders, "placed_at").
			Per(schema.IntervalMonth).
			Last(12).
			Label("Orders per month"),
		//#endregion infolists/icon-entry/sparkline-entry-1
	)
}
