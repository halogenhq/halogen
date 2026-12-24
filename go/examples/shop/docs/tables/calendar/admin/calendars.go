// Package admin holds the samples of the page "Calendar" (docs/tables/calendar.md).
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/calendar/1

// ProductsTable offers the products on a calendar, by when their sale starts.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.SaleStartsAt).DateTime(),
	).Calendar(table.NewCalendar(&p.SaleStartsAt))
}

// ProductForm holds the fields that a move on the calendar writes.
func ProductForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt),
		form.NewDateTimePicker(&p.SaleEndsAt),
	)
}

//#endregion tables/calendar/1

//#region tables/calendar/end

// SalesTable shows each sale from its start to its end.
func SalesTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Calendar(table.NewCalendar(&p.SaleStartsAt).End(&p.SaleEndsAt))
}

//#endregion tables/calendar/end

//#region tables/calendar/title

// SalesBySKUTable names each sale by its product's SKU.
func SalesBySKUTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Calendar(table.NewCalendar(&p.SaleStartsAt).
			End(&p.SaleEndsAt).
			Title(&p.SKU))
}

//#endregion tables/calendar/title

//#region tables/calendar/color

// GreenSalesTable draws the sales in green.
func GreenSalesTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Calendar(table.NewCalendar(&p.SaleStartsAt).
			End(&p.SaleEndsAt).
			Color(schema.ColorSuccess))
}

//#endregion tables/calendar/color

//#region tables/calendar/default-view

// OrdersByWeekTable shows when customers order, by week.
func OrdersByWeekTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Calendar(table.NewCalendar(&o.PlacedAt).DefaultView(schema.CalendarViewWeek))
}

//#endregion tables/calendar/default-view

//#region tables/calendar/without-moves

// PlacedOrdersTable keeps each order on the day that it was placed.
func PlacedOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Calendar(table.NewCalendar(&o.PlacedAt).WithoutMoves())
}

//#endregion tables/calendar/without-moves
