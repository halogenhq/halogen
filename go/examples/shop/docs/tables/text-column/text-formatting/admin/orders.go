package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OwnCurrencyTable shows each total in the currency of the order's country.
func OwnCurrencyTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		//#region tables/text-column/text-formatting-money-with
		table.NewTextColumn(&o.Total).MoneyFunc(func(o *models.Order) string {
			switch o.ShippingCountry {
			case "United Kingdom":
				return "GBP"
			case "France":
				return "EUR"
			default:
				return "USD"
			}
		}),
		//#endregion tables/text-column/text-formatting-money-with
	)
}

// PlacedTable shows the day and the time each order was placed.
func PlacedTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-3
		table.NewTextColumn(&o.PlacedAt).DateTime(),
		//#endregion tables/text-column/text-formatting-3
	)
}

// PlacedTimeTable shows the time alone, under a group heading of the day.
func PlacedTimeTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-4
		table.NewTextColumn(&o.PlacedAt).Time(),
		//#endregion tables/text-column/text-formatting-4
	)
}

// PlacedAgoTable shows how long ago each order was placed.
func PlacedAgoTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-5
		table.NewTextColumn(&o.PlacedAt).Since(),
		//#endregion tables/text-column/text-formatting-5
	)
}

// PlacedLongTable writes out the month each order was placed in.
func PlacedLongTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-6
		table.NewTextColumn(&o.PlacedAt).
			Date().
			DateStyle(schema.DateStyleLong),
		//#endregion tables/text-column/text-formatting-6
	)
}

// PlacedSecondsTable shows the time each order was placed to the second.
func PlacedSecondsTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-7
		table.NewTextColumn(&o.PlacedAt).
			DateTime().
			TimeStyle(schema.DateStyleMedium),
		//#endregion tables/text-column/text-formatting-7
	)
}

// AgoWithDateTable shows the day an order was placed on hover.
func AgoWithDateTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-8
		table.NewTextColumn(&o.PlacedAt).Since().DateTooltip(),
		//#endregion tables/text-column/text-formatting-8
	)
}

// AgoWithDateTimeTable shows the day and the time on hover.
func AgoWithDateTimeTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-9
		table.NewTextColumn(&o.PlacedAt).
			Since().
			DateTimeTooltip(),
		//#endregion tables/text-column/text-formatting-9
	)
}

// DateWithTimeTable shows the time an order was placed on hover.
func DateWithTimeTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-10
		table.NewTextColumn(&o.PlacedAt).Date().TimeTooltip(),
		//#endregion tables/text-column/text-formatting-10
	)
}

// DateTimeWithAgoTable shows how long an order has waited on hover.
func DateTimeWithAgoTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-11
		table.NewTextColumn(&o.PlacedAt).
			DateTime().
			SinceTooltip(),
		//#endregion tables/text-column/text-formatting-11
	)
}

// ShippedInBerlinTable shows the shipping times in the warehouse's time
// zone.
func ShippedInBerlinTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-12
		table.NewTextColumn(&o.ShippedAt).
			DateTime().
			Timezone("Europe/Berlin"),
		//#endregion tables/text-column/text-formatting-12
	)
}

// EurosTable writes the totals in euros, the German way.
func EurosTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		//#region tables/text-column/text-formatting-16
		table.NewTextColumn(&o.Total).Money("EUR").Locale("de-DE"),
		//#endregion tables/text-column/text-formatting-16
	)
}

// NoteBadgesTable splits the notes into a badge for each part.
func NoteBadgesTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-22
		table.NewTextColumn(&o.Notes).Separator(";").Badge(),
		//#endregion tables/text-column/text-formatting-22
	)
}

// MarkdownNotesTable shows the notes written in Markdown, up to two lines.
func MarkdownNotesTable(o *models.Order) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-23
		table.NewTextColumn(&o.Notes).Markdown().LineClamp(2),
		//#endregion tables/text-column/text-formatting-23
	)
}
