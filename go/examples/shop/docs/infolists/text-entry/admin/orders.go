// Package admin holds the samples of docs/infolists/text-entry.md that a
// panel's package holds.
package admin

import (
	"context"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region infolists/text-entry/2

// InvalidDate shows the boot's problem with a date on a string.
func InvalidDate(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.Number).DateTime())
}

//#endregion infolists/text-entry/2

// NumberInfolist shows the order number after a number sign.
func NumberInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/4
		entries.NewTextEntry(&o.Number).Prefix("#"),
		//#endregion infolists/text-entry/4
	)
}

//#region infolists/text-entry/8

// NotesLineInfolist shows the first line of the notes in one column.
func NotesLineInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.Notes).LineClamp(1).ColumnSpan(1))
}

//#endregion infolists/text-entry/8

// ShipsToInfolist puts a map pin before the destination.
func ShipsToInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/11
		entries.NewTextEntry(&o.ShippingCountry).
			Label("Ships to").
			Icon(schema.IconMapPin),
		//#endregion infolists/text-entry/11
	)
}

//#region infolists/text-entry/12

// GreenPinInfolist colors the destination's pin.
func GreenPinInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.ShippingCountry).
		Icon(schema.IconMapPin).
		IconColor(schema.ColorSuccess))
}

//#endregion infolists/text-entry/12

//#region infolists/text-entry/13

// PinAfterInfolist puts the pin after the destination.
func PinAfterInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.ShippingCountry).
		Icon(schema.IconMapPin).
		IconPosition(schema.IconPositionAfter))
}

//#endregion infolists/text-entry/13

// NoteIconInfolist marks an order that has a note.
func NoteIconInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/icon-of-record
		entries.NewTextEntry(&o.Number).IconFunc(func(order *models.Order) schema.Icon {
			if order.Notes == nil {
				return ""
			}

			return schema.IconMessageSquare
		}),
		//#endregion infolists/text-entry/icon-of-record
	)
}

//#region infolists/text-entry/14

// StatusInfolist shows the status as a badge in its color.
func StatusInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.Status).
			Badge().
			EnumLabels(models.OrderStatuses...).
			EnumColors(models.OrderStatuses...),
	)
}

//#endregion infolists/text-entry/14

//#region infolists/text-entry/badge-icon

// StatusIconInfolist shows the status as a badge with its icon.
func StatusIconInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.Status).
			Badge().
			EnumLabels(models.OrderStatuses...).
			EnumColors(models.OrderStatuses...).
			EnumIcons(models.OrderStatuses...),
	)
}

//#endregion infolists/text-entry/badge-icon

//#region infolists/text-entry/16

// PlacedDayInfolist shows the day the order was placed.
func PlacedDayInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.PlacedAt).Date())
}

//#endregion infolists/text-entry/16

// ShippedInfolist shows when the order shipped.
func ShippedInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/17
		entries.NewTextEntry(&o.ShippedAt).
			DateTime().
			Placeholder("Not shipped yet"),
		//#endregion infolists/text-entry/17
	)
}

//#region infolists/text-entry/18

// PlacedTimeInfolist shows the time of day the order was placed.
func PlacedTimeInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.PlacedAt).Time())
}

//#endregion infolists/text-entry/18

//#region infolists/text-entry/19

// LongDateInfolist spells out the month of the day placed.
func LongDateInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.PlacedAt).
		Date().
		DateStyle(schema.DateStyleLong))
}

//#endregion infolists/text-entry/19

//#region infolists/text-entry/20

// SecondsInfolist shows the time placed with its seconds.
func SecondsInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.PlacedAt).
		Time().
		TimeStyle(schema.DateStyleMedium))
}

//#endregion infolists/text-entry/20

// PlacedAgoTooltipInfolist shows how long ago the order was placed, with the exact
// time on hover.
func PlacedAgoTooltipInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/21
		entries.NewTextEntry(&o.PlacedAt).Since().DateTimeTooltip(),
		//#endregion infolists/text-entry/21
	)
}

// WarehouseTimeInfolist shows the shipment in the warehouse's time.
func WarehouseTimeInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/22
		entries.NewTextEntry(&o.ShippedAt).
			Label("Shipped, warehouse time").
			DateTime().
			Timezone("America/Chicago"),
		//#endregion infolists/text-entry/22
	)
}

// TotalInfolist shows the total in dollars.
func TotalInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/25
		entries.NewTextEntry(&o.Total).Money("USD"),
		//#endregion infolists/text-entry/25
	)
}

// OwnCurrencyInfolist shows the total in the currency of the order's country.
func OwnCurrencyInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/money-with
		entries.NewTextEntry(&o.Total).MoneyFunc(func(o *models.Order) string {
			switch o.ShippingCountry {
			case "United Kingdom":
				return "GBP"
			case "France":
				return "EUR"
			default:
				return "USD"
			}
		}),
		//#endregion infolists/text-entry/money-with
	)
}

//#region infolists/text-entry/26

// EuroTotalInfolist writes the total as German does, whatever the viewer's
// language.
func EuroTotalInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.Total).Money("EUR").Locale("de-DE"))
}

//#endregion infolists/text-entry/26

//#region infolists/text-entry/31

// MarkdownNotesInfolist renders the notes' Markdown across the grid.
func MarkdownNotesInfolist(o *models.Order) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&o.Notes).Markdown().ColumnSpanFull())
}

//#endregion infolists/text-entry/31

//#region infolists/text-entry/36

// LinesInfolist counts an order's lines and units, averages their prices and
// says whether it has any.
func LinesInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewCountTextEntry(&o.Items).Label("Order lines"),
		entries.NewSumTextEntry(&o.Items, func(o *models.OrderItem) *int32 { return &o.Quantity }).Label("Units"),
		entries.NewAvgTextEntry(&o.Items, func(o *models.OrderItem) *numeric.Decimal { return &o.UnitPrice }).
			Label("Average line price").
			Money("USD"),
		entries.NewExistsTextEntry(&o.Items).Label("Has items"),
	)
}

//#endregion infolists/text-entry/36

// OneLineNotesInfolist keeps the notes on one line.
func OneLineNotesInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/without-wrap
		entries.NewTextEntry(&o.Notes).WithoutWrap().ColumnSpan(1),
		//#endregion infolists/text-entry/without-wrap
	)
}

// DeliverAfterInfolist shows the time of day a customer asked for.
func DeliverAfterInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/clock-time
		entries.NewTextEntry(&o.DeliverAfter).Time(),
		//#endregion infolists/text-entry/clock-time
	)
}

// PlacedAgoInfolist shows how long ago the order was placed.
func PlacedAgoInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/since
		entries.NewTextEntry(&o.PlacedAt).Since(),
		//#endregion infolists/text-entry/since
	)
}

//#region infolists/text-entry/date-tooltips

// DateTooltipsInfolist shows another format of each time on hover.
func DateTooltipsInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.PlacedAt).Since().DateTooltip(),
		entries.NewTextEntry(&o.ShippedAt).Date().TimeTooltip(),
		entries.NewTextEntry(&o.CreatedAt).DateTime().SinceTooltip(),
	)
}

//#endregion infolists/text-entry/date-tooltips

// WholeDollarsInfolist leaves the cents out.
func WholeDollarsInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/whole-money
		entries.NewTextEntry(&o.Total).Money("USD").Numeric(0),
		//#endregion infolists/text-entry/whole-money
	)
}

// CurrencyInfolist names the currency of the orders.
func CurrencyInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/currency-name
		entries.NewComputedTextEntry("currency", func(_ context.Context, _ *models.Order) string { return "USD" }).
			CurrencyName(),
		//#endregion infolists/text-entry/currency-name
	)
}

// CustomerCardInfolist opens a card of the order's customer beside their name.
func CustomerCardInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/peek
		entries.NewTextEntry(&o.Customer.Name).
			Label("Customer").
			Peek(),
		//#endregion infolists/text-entry/peek
	)
}

// CustomerContactInfolist opens the customer's email and phone alone.
func CustomerContactInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/peek-with
		entries.NewTextEntry(&o.Customer.Name).
			Label("Customer").
			PeekFunc(func(c *models.Customer) *entries.Peek { return entries.NewPeek(&c.Email, &c.Phone) }),
		//#endregion infolists/text-entry/peek-with
	)
}
