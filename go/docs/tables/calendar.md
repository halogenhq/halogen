# Calendar

Show records by month, week or day, and let your team move them to another time.

## Introduction

If your team plans by date, a calendar is easier to read than a list. It shows each record on its day, such as each product on the day its sale starts. Pass a calendar of that date to the table's `Calendar` method:

```go title="admin/products.go" preview="November 2026 with five products on the days that their sales start, two of them on November 27."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products puts each product on the day that its sale starts.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewDateTimePicker(&p.SaleStartsAt),
				form.NewDateTimePicker(&p.SaleEndsAt),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
				table.NewTextColumn(&p.SaleStartsAt).DateTime(),
			).Calendar(table.NewCalendar(&p.SaleStartsAt))
		})
}

```

The list still opens as rows. Your team chooses **Calendar** in the toolbar, or under **Display** where the list is narrow. A [saved view](tabs-and-saved-views.md#saved-views) remembers the choice.

The search, the filters and the tabs apply to the calendar too. A product without a start date doesn't appear on it.

## Choosing the dates

`table.NewCalendar` takes a pointer to a field that holds a `time.Time` or a `date.Date`. The field may also be a pointer to one.

Times appear in the [time zone of the panel](../panels/languages.md#time-zones), or in the user's own if you set one. A date without a time takes the whole day.

### Showing how long a record takes

A sale lasts several days. To draw it from its first moment to its last, pass the second date to `End`:

```go title="admin/products.go" preview="November 2026 with bars across the days of each sale, such as Trail Backpack from November 10 to 14."

// SalesTable shows each sale from its start to its end.
func SalesTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Calendar(table.NewCalendar(&p.SaleStartsAt).End(&p.SaleEndsAt))
}

```

Both columns must hold the same kind of value. If they hold dates without a time, the end is the last day of the record.

If a record has a time but no end, it takes one hour in the week and the day.

### Naming the records

By default, a record appears under the title of its resource. If your team knows the products by their code, you may show another column using `Title`:

```go title="admin/products.go" preview="The same sales in November 2026, named by codes such as BAG-2002."

// SalesBySKUTable names each sale by its product's SKU.
func SalesBySKUTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Calendar(table.NewCalendar(&p.SaleStartsAt).
			End(&p.SaleEndsAt).
			Title(&p.SKU))
}

```

### Coloring the records

By default, the records have the primary color of your panel. If that color is dark, they look gray. To make them stand out, pass another color to `Color`:

```go title="admin/products.go" preview="The sales of November 2026 as green bars."

// GreenSalesTable draws the sales in green.
func GreenSalesTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Calendar(table.NewCalendar(&p.SaleStartsAt).
			End(&p.SaleEndsAt).
			Color(schema.ColorSuccess))
}

```

You may use one of the six colors of the panel or [a color of your own](../panels/appearance.md#adding-a-color).

To tell the records apart, give each one a color of its own using `ColorFunc`. Here the first letters of a code say what kind of product is on sale, and the color follows them:

```go title="admin/products.go" preview="The sales of November 2026 by code. AUD-1001 and AUD-1002 are blue, BAG-2001 and BAG-2002 are green, and HOM-3001 has the panel’s primary color."

// SalesByKindTable colors each sale by the kind of product that its SKU
// starts with.
func SalesByKindTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Calendar(table.NewCalendar(&p.SaleStartsAt).
			End(&p.SaleEndsAt).
			Title(&p.SKU).
			ColorFunc(func(product *models.Product) schema.Color {
				switch kind, _, _ := strings.Cut(product.SKU, "-"); kind {
				case "AUD":
					return schema.ColorInfo
				case "BAG":
					return schema.ColorSuccess
				default:
					return ""
				}
			}))
}

```

The function runs on the server for each record that the calendar shows. Return an empty string to keep the color of the calendar. In the agenda, a record has a dot of its color beside it.

Not everyone can tell two colors apart, and a screen reader doesn't read them. Name the records so that the name says what the color does, as the codes do here.

The color belongs to the calendar alone. To tint a record in the list and on a [board](board.md), [color its row](layout.md#coloring-a-row).

## Choosing the first view

Your team may switch between the month, the week, the day and an agenda, which lists the month's records by day. By default, the calendar opens on the month. Where a month has no room, as on a phone, it opens on the agenda.

To open on the orders of a week, hour by hour, pass the week to `DefaultView`:

```go title="admin/orders.go" preview="The week of November 8 to 14, 2026 by the hour, with orders at the times that they were placed."

// OrdersByWeekTable shows when customers order, by week.
func OrdersByWeekTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Calendar(table.NewCalendar(&o.PlacedAt).DefaultView(schema.CalendarViewWeek))
}

```

The address keeps the view and the date, so you may link to a week with `?layout=calendar&calendar=week&date=2026-12-24`.

### Showing a busy month

A day of the month shows three records. If there are more, a link such as **+2 more** opens that day.

The calendar loads up to 1,000 records at a time, and tells the user when there are more. To change this number, set the table's [selection limit](sorting-and-pagination.md#limiting-bulk-selection).

Since the calendar loads the visible days at once, it can't be combined with [cursor pagination or infinite scrolling](sorting-and-pagination.md#paginating-large-tables).

## Moving records

Your team may drag a record to another day or time. If the calendar has an end, they may also drag the edge of a record to make it longer or shorter.

On the keyboard, Space picks up the focused record and the arrow keys move it. Shift with the arrow keys changes its end. Space puts the record down, and Escape returns it to its place.

A move saves the dates like an [editable column](editable-columns.md#saving-a-change). This means that:

- the form needs a field for the start, and one for the end if you use it, or the panel doesn't start
- the rules of those fields check the dates
- the end can't come before the start
- the user needs the `Update` ability for the record
- the user may see both dates

If the server refuses the move, the record goes back and the user reads why.

### Keeping records in place

Some dates are facts, such as when an order was placed. To keep the records where they are, use `WithoutMoves`:

```go title="admin/orders.go"

// PlacedOrdersTable keeps each order on the day that it was placed.
func PlacedOrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		Calendar(table.NewCalendar(&o.PlacedAt).WithoutMoves())
}

```

The form then doesn't need a field for the date.

## Opening and creating records

A click on a record does the same as a [click on its row](layout.md#choosing-what-a-click-does).

If the user may create records, they may also select a day or a few hours. The create page then opens with the start and the end filled in.

## Putting a calendar on a dashboard

You may show the calendar of a resource on a [dashboard](../widgets/dashboards.md). Return a `widgets.NewCalendarWidget` from your widget. This one opens on the agenda, using the `View` method:

```go title="admin/widgets/sales.go" preview="A widget headed Sales that lists the products of November 2026 by the day that their sales start."
import (
	"context"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// Sales is the month's sales, day by day.
type Sales struct{}

// Heading returns the calendar's heading.
func (Sales) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Sales"
}

// Content returns the products' calendar.
func (Sales) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.CalendarWidget[models.Product], error) {
	return widgets.NewCalendarWidget[models.Product]().View(schema.CalendarViewAgenda), nil
}

```

The resource's table must have a calendar of its own. The widget shows it across the width of the dashboard, to users who may list the records.

You may narrow the records using `Scope` and `Filter`, as in a [table widget](../widgets/dashboards.md#table-widgets).

## Available methods

| Option | Method | Does |
|---|---|---|
| Calendar | `Calendar` on the table | Offer a calendar beside the rows. |
| Start | `NewCalendar` | Choose the date that places a record. |
| End | `End` | Show how long a record takes. |
| Name | `Title` | Name the records by another column. |
| Color | `Color` | Draw the records in another color. |
| Color by record | `ColorFunc` | Give each record a color of its own. |
| First view | `DefaultView` | Open on the week, the day or the agenda. |
| Moves | `WithoutMoves` | Keep the records in place. |

### Calendar widget

| Option | Method | Does |
|---|---|---|
| Widget | `NewCalendarWidget` | Show the calendar of a resource. |
| First view | `View` | Open on another view than the table's. |
| Records | `Scope` | Narrow the records for good. |
| Filter | `Filter` | Set a filter to start with. |
