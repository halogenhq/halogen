package admin

import (
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrdersPerMonthInfolist draws how a customer's orders come in.
func OrdersPerMonthInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/sparkline-entry/1
		entries.NewSparklineEntry(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
			Per(schema.IntervalMonth).
			Last(12).
			Label("Orders per month"),
		//#endregion infolists/sparkline-entry/1
	)
}

// OrdersPerDayInfolist draws the customer's orders of the last 30 days.
func OrdersPerDayInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/sparkline-entry/days
		entries.NewSparklineEntry(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
			Label("Orders in the last 30 days"),
		//#endregion infolists/sparkline-entry/days
	)
}

// SpentPerMonthInfolist draws what a customer spends.
func SpentPerMonthInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/sparkline-entry/sum
		entries.NewSparklineEntry(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
			Sum(func(o *models.Order) *numeric.Decimal { return &o.Total }).
			Per(schema.IntervalMonth).
			Last(12).
			Label("Spent per month"),
		//#endregion infolists/sparkline-entry/sum
	)
}

// GreenOrdersInfolist draws a customer's orders in green.
func GreenOrdersInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/sparkline-entry/color
		entries.NewSparklineEntry(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
			Per(schema.IntervalMonth).
			Last(12).
			Color(schema.ColorSuccess).
			Label("Orders per month"),
		//#endregion infolists/sparkline-entry/color
	)
}
