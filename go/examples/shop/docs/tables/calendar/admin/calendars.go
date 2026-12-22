// Package admin holds the samples of the page "Calendar" (docs/tables/calendar.md).
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/calendar/1

// OrdersTable offers the orders on a calendar, by the day that they ship.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.ShippedAt).DateTime(),
	).Calendar(table.NewCalendar(&o.ShippedAt))
}

// OrderForm holds the field that a move on the calendar writes.
func OrderForm(o *models.Order) *form.Form {
	return form.New(form.NewDateTimePicker(&o.ShippedAt))
}

//#endregion tables/calendar/1

//#region tables/calendar/2

// PlacedOrdersTable shows when customers order, by week.
func PlacedOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Calendar(table.NewCalendar(&o.PlacedAt).
			DefaultView(schema.CalendarViewWeek).
			WithoutMoves())
}

//#endregion tables/calendar/2
