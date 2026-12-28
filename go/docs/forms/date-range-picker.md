# Date Range Picker

Let your team choose a start and an end from one calendar.

## Introduction

A date range picker fills in a start and an end from one calendar, and saves them in two columns. Pass a pointer to the start field and then the end field to `form.NewDateRangePicker`:

```go title="admin/products.go" preview="A calendar under the Sale starts at and Sale ends at inputs, with 27 to 30 November 2026 chosen."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products picks the days of a product's sale.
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
				form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

Your team picks the start and then the end. They may also type each one in its own input.

Both columns must hold the same kind of value, such as two moments or two dates, or the panel doesn't start.

You don't need a rule to compare the two. The server checks that the end isn't earlier than the start.

If the columns are nullable, your team may leave it empty or clear it. They can't save only one of the two dates.

## Labeling the range

By default, the range takes the label of its start column. You may name the whole range using the `Label` method:

```go title="admin/products.go" preview="A range named Sale window, with inputs for its start and end."

// SaleWindowForm names the whole range.
func SaleWindowForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Label("Sale window"),
	)
}

```

To rename the two inputs, use `StartLabel` and `EndLabel`:

```go title="admin/products.go" preview="A range named Sale whose inputs are named Starts and Ends."

// SaleEndsForm names each end of the range.
func SaleEndsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			Label("Sale").
			StartLabel("Starts").
			EndLabel("Ends"),
	)
}

```

If the names of the inputs say enough, you may hide the range's own label using `HiddenLabel`. Screen readers still read it.

You may also explain the range below its inputs using `HelperText`:

```go title="admin/products.go" preview="A range named Sale with a sentence below it about the sale price."

// SaleHelpForm says what the range sets.
func SaleHelpForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			Label("Sale").
			HelperText("The store shows the sale price between these times."),
	)
}

```

## Requiring the range

The `Required` method asks for both ends:

```go title="admin/products.go" preview="A range whose start and end are both marked as required."

// RequiredSaleForm requires both ends.
func RequiredSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Required(),
	)
}

```

If the columns can't hold `null`, the range is already required.

## Picking days without times

If the hours don't matter, you may hide the times using `WithoutTime`:

```go title="admin/products.go" preview="Two date inputs side by side, 11/27/2026 and 11/30/2026, without times."

// SaleDaysForm runs the sale from one day to another.
func SaleDaysForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).WithoutTime(),
	)
}

```

If the columns hold moments, Halogen saves midnight UTC of each day. If they hold dates, the range never shows a time.

## Hiding the seconds

By default, both times include seconds. You may leave them out using `WithoutSeconds`:

```go title="admin/products.go" preview="A range from 12:00 AM to 11:45 PM, without seconds."

// SaleMinutesForm picks both ends to the minute.
func SaleMinutesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).WithoutSeconds(),
	)
}

```

If your [panel's defaults](fields.md#setting-panel-defaults) hide the seconds, you may show them on this range using `Seconds`:

```go title="admin/products.go"

// SaleSecondsForm shows the seconds, whatever the panel hides.
func SaleSecondsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Seconds(),
	)
}

```

## Choosing a time zone

By default, the range shows both times in the user's time zone. To show them in the time zone of a place, pass the zone's name to `Timezone`:

```go title="admin/products.go" preview="A range from midnight on 27 November to 11:45 PM on 30 November, beside the offset GMT-5."

// NewYorkSaleForm picks the sale on New York time.
func NewYorkSaleForm(p *models.Product) *form.Form {
	return form.New(
		// Black Friday runs on New York time, wherever your team works.
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Timezone("America/New_York"),
	)
}

```

The form still sends both moments in UTC.

## Limiting the dates

You may limit both ends using `MinDate` and `MaxDate`. The `DisabledDates` method crosses out single days:

```go title="admin/products.go" preview="A calendar limited to November 2026, with 26 November crossed out."

// NovemberSaleForm keeps the sale in November, off Thanksgiving.
func NovemberSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			MinDate(date.Date{Year: 2026, Month: time.November, Day: 1}).
			MaxDate(date.Date{Year: 2026, Month: time.November, Day: 30}).
			DisabledDates(date.Date{Year: 2026, Month: time.November, Day: 26}),
	)
}

```

In the calendar, nobody can start or end the range on a disabled date, or choose a range that goes over one. The server only checks the start and the end.

To require a start in the future, use the `AfterDate` method. The server checks it when someone saves the form:

```go title="admin/products.go"

// UpcomingSaleForm starts the sale in the future.
func UpcomingSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).AfterDate(form.RelativeDateNow),
	)
}

```

To require a day after today, pass `form.RelativeDateToday`. The end needs no rule of its own because it can't be earlier than the start.

## Choosing times at intervals

You may turn each time into a list using `MinutesStep`:

```go title="admin/products.go" preview="An open list of times every 15 minutes for the start of the range."

// QuarterHourSaleForm starts and ends the sale on a quarter hour.
func QuarterHourSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).MinutesStep(15),
	)
}

```

The step works as it does for a [date and time picker](date-time-picker.md#choosing-times-at-intervals).

## Adjusting the calendar

By default, a week starts on the day that is usual in your panel's [date format](../panels/languages.md#write-numbers-in-the-readers-locale). You may choose another day using `FirstDayOfWeek`:

```go title="admin/products.go" preview="An empty range whose calendar has weeks starting on Monday."

// SaleCalendarForm starts the calendar's weeks on Monday.
func SaleCalendarForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			FirstDayOfWeek(time.Monday),
	)
}

```

## Showing the range when it applies

You may show the range only while a [condition](conditional-fields.md) holds. In this example, it appears once the product has a sale price:

```go title="admin/products.go" preview="A Sale price of 199.00 with the date range below it."

// PricedSaleForm shows the range once the sale has a price.
func PricedSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			VisibleWhen(form.Field(&p.SalePrice).Filled()),
	)
}

```

The `HiddenWhen` method does the opposite. Both methods act on the two dates together, and a hidden range saves neither of them.

To leave the range out of the create or edit page, use `HiddenOn` as you would for [any field](fields.md#showing-a-field-on-particular-pages).

## Placing the range in the form

A range takes one place in the form's columns, as a single field does. It has the same `ColumnSpan`, `ColumnSpanFull`, `ResponsiveColumnSpan`, `ColumnStart` and `ColumnOrder` methods as [other fields](fields.md#arranging-fields-in-columns).

## Available methods

A range only has the methods in this table, not all of those that other fields share.

| Option | Method | Does |
|---|---|---|
| Range | `NewDateRangePicker` | Fill two columns from one calendar. |
| Range label | `Label` | Name the whole range. |
| Hidden label | `HiddenLabel` | Show the names of the inputs alone. |
| End labels | `StartLabel`, `EndLabel` | Name each input. |
| Help | `HelperText` | Explain the range below its inputs. |
| Required | `Required` | Ask for both ends. |
| Days alone | `WithoutTime` | Pick dates without times. |
| Seconds | `WithoutSeconds`, `Seconds` | Hide the seconds, or show them again. |
| Time zone | `Timezone` | Show both times in another time zone. |

| Dates | `MinDate`, `MaxDate`, `DisabledDates` | Limit the dates on offer. |
| Relative start | `AfterDate` | Require a start after today or now. |

| Intervals | `MinutesStep` | Offer the times at a step of minutes. |
| Calendar | `FirstDayOfWeek` | Choose the first weekday. |
| Conditions | `VisibleWhen`, `HiddenWhen` | Follow another field's value. |
| Pages | `HiddenOn` | Choose the pages that show the range. |


| Width | `ColumnSpan`, `ColumnSpanFull`, `ResponsiveColumnSpan` | Span more of the form's columns. |
| Position | `ColumnStart`, `ColumnOrder` | Choose the column and order. |
