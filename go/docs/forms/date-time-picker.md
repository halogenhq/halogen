# Date & Time Picker

Let your team pick a date, a time of day or both.

## Introduction

A date and time picker lets your team type a date and time or choose the date from a calendar:

```go title="admin/orders.go" preview="An open calendar under the Shipped at input, with 15 November 2026 chosen."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders picks when an order left the warehouse.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewDateTimePicker(&o.ShippedAt),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		})
}

```

The field may be a `time.Time` or a `date.Date`, or a pointer to one.

The picker shows a moment in the user's time zone, with its offset beside the time. The form always sends it in UTC, so two people in different places save the same moment. When several inputs beside each other share a time zone, the form shows it once, after the last of them.

If the user chooses a date without a time, the picker fills in midnight. If they clear the input, a nullable column saves `null`.

Like every field, a picker has methods for its [label, help and required mark](fields.md). For a start and an end, use a [date range picker](date-range-picker.md).

## Picking a date without a time

For a birthday or a due date, use `form.NewDatePicker`. It returns the same picker without the time:

```go title="admin/customers.go" preview="A Birthday input holding 04/12/1988, with help text and no time."

// BirthdayForm picks a birthday.
func BirthdayForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewDatePicker(&c.Birthday).HelperText("The shop sends a coupon on the day."),
	)
}

```

In the calendar, your team picks the month and the year from their own lists. The years go from ten years before the one shown to ten years after it. If you set both an [earliest and a latest date](#limiting-the-dates), they go from one to the other instead.

You may also call the `WithoutTime` method on a date and time picker:

```go title="admin/products.go"

// SaleDayForm picks the day the sale starts.
func SaleDayForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).WithoutTime(),
	)
}

```

If the column holds a moment, Halogen saves midnight UTC of the chosen date, and the date reads the same in every time zone. A record keeps the time that it has until someone chooses another date. A date column never shows a time, so you don't need this method there.

## Hiding the seconds

By default, the time includes seconds. You may leave them out using the `WithoutSeconds` method. A time that the user chooses is then saved with zero seconds:

```go title="admin/orders.go" preview="A Shipped at input whose time reads 04:05 PM, without seconds."

// WholeMinutesForm picks hours and minutes.
func WholeMinutesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).WithoutSeconds(),
	)
}

```

If your [panel's defaults](fields.md#setting-panel-defaults) hide the seconds everywhere, you may show them on one picker using `Seconds`:

```go title="admin/orders.go"

// SecondsForm shows the seconds, whatever the panel hides.
func SecondsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).Seconds(),
	)
}

```

## Working with time zones

### Choosing a time zone

Sometimes the time belongs to a place rather than to the person who reads it. You may show it in that place's time zone by passing the zone's name to the `Timezone` method:

```go title="admin/orders.go" preview="A Shipped at input showing 10:05 AM beside the offset GMT-6."

// WarehouseForm picks the time on the warehouse's clock.
func WarehouseForm(o *models.Order) *form.Form {
	return form.New(
		// The warehouse hands parcels to the carrier on Chicago time.
		form.NewDateTimePicker(&o.ShippedAt).Timezone("America/Chicago"),
	)
}

```

The form still sends the moment in UTC. The panel doesn't start if the time zone doesn't exist, or if the field holds a date alone or a local time.

### Keeping a local time

An appointment at 10 am should stay at 10 am, whatever the reader's time zone. For this, use the `WithoutTimezone` method on a `time.Time` field:

```go title="admin/pickups.go" preview="A Collect at input holding 10:00 AM on 20 November 2026, with no offset beside it."

// PickupInput is when a customer collects an order at the counter.
type PickupInput struct {
	CollectAt time.Time `json:"collect_at"`
}

// PickupFields take the local time of a pickup.
func PickupFields(in *PickupInput) []form.Component {
	return []form.Component{form.NewDateTimePicker(&in.CollectAt).WithoutTimezone().Required()}
}

```

Halogen doesn't convert the time. The field holds 10 am as 10 am UTC.

## Limiting the dates

You may set the earliest and latest dates using `MinDate` and `MaxDate`. Your team may still choose these two dates, and the calendar offers nothing outside them:

```go title="admin/products.go" preview="A calendar for November 2026 that offers no day of December and no other month."

// NovemberSaleForm starts the sale in November.
func NovemberSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).
			MinDate(date.Date{Year: 2026, Month: time.November, Day: 1}).
			MaxDate(date.Date{Year: 2026, Month: time.November, Day: 30}),
	)
}

```

If some days in between aren't available, pass them to the `DisabledDates` method. The calendar crosses them out:

```go title="admin/orders.go" preview="A calendar for December 2026 with 25 December and 1 January crossed out."

// CarrierHolidaysForm leaves out the days without a collection.
func CarrierHolidaysForm(o *models.Order) *form.Form {
	return form.New(
		// The carrier doesn't collect on public holidays.
		form.NewDateTimePicker(&o.ShippedAt).DisabledDates(
			date.Date{Year: 2026, Month: time.December, Day: 25},
			date.Date{Year: 2027, Month: time.January, Day: 1},
		),
	)
}

```

The server checks all of these limits too. If the picker shows a time, each day starts at midnight in the time zone it shows.

### Comparing with today or now

The `AfterDate` method requires a date after today or a time after now. The server checks it when the user saves the form:

```go title="admin/products.go"

// FutureSaleForm starts the sale in the future.
func FutureSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).AfterDate(form.RelativeDateNow),
	)
}

```

To accept only the past, use `BeforeDate`:

```go title="admin/orders.go"

// PastOrderForm takes an order that was already placed.
func PastOrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.PlacedAt).BeforeDate(form.RelativeDateNow),
	)
}

```

`form.RelativeDateNow` compares the exact moment, and `form.RelativeDateToday` compares whole days. With `form.RelativeDateToday`, both methods refuse any time today.

If the picker has no time, today counts as before now, because the day has already begun.

### Comparing with another picker

You may compare a picker with another field of the same form. In this example, a sale can't end before it starts, but it may end at the same moment:

```go title="admin/products.go"

// SaleDatesForm ends the sale no earlier than it starts.
func SaleDatesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt),
		form.NewDateTimePicker(&p.SaleEndsAt).AfterOrEqual(&p.SaleStartsAt),
	)
}

```

If the two can't be equal, use `After`. For the opposite direction, use `Before` or `BeforeOrEqual`:

```go title="admin/products.go"

// SaleBeforeForm starts the sale before it ends.
func SaleBeforeForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).Before(&p.SaleEndsAt),
		form.NewDateTimePicker(&p.SaleEndsAt),
	)
}

```

The error appears on the field that has the method. Compare a date with a date and a moment with a moment.

## Choosing times at intervals

You may offer only some times using `MinutesStep`. Your team then chooses the time from a list:

```go title="admin/products.go" preview="An open list of times every 15 minutes, starting at 12:00 AM."

// QuarterHoursForm starts the sale on a quarter hour.
func QuarterHoursForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).MinutesStep(15),
	)
}

```

The step goes from 1 to 59 minutes, and the list starts again with each hour. For example, a step of 25 offers 9:00, 9:25, 9:50 and then 10:00.

A time from the list has no seconds, even if you call `Seconds`.

## Adjusting the calendar

By default, a week starts on the day that is usual in your panel's [date format](../panels/languages.md#write-numbers-in-the-readers-locale). You may choose another day using `FirstDayOfWeek`:

```go title="admin/orders.go" preview="A calendar for November 2026 whose weeks start on Monday."

// WorkingWeekForm starts the calendar's weeks on Monday.
func WorkingWeekForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).FirstDayOfWeek(time.Monday),
	)
}

```

## Adding an icon

You may show an icon before the date using `PrefixIcon`:

```go title="admin/orders.go" preview="A Shipped at input with a truck before the date."

// ShippedIconForm shows a truck before the date.
func ShippedIconForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).PrefixIcon(schema.IconTruck),
	)
}

```

To put it after the date, use `SuffixIcon`:

```go title="admin/orders.go" preview="A Shipped at input with a truck between the date and the calendar button."

// ShippedSuffixForm shows a truck after the date.
func ShippedSuffixForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).SuffixIcon(schema.IconTruck),
	)
}

```

## Using the browser's picker

You may use the date input that comes with the browser or phone by calling the `Native` method:

```go title="admin/orders.go" preview="A Shipped at input drawn by the browser, with the date and time in one box."

// NativeForm uses the browser's own input.
func NativeForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).Native(),
	)
}

```

The browser follows the earliest and latest dates. It doesn't cross out disabled dates, list the times at your interval or start the week on the day you chose. The server still checks the disabled dates and the interval.

## Setting a default value

You may fill in the date on the create page using the `Default` method:

```go title="admin/products.go"

// NextSaleForm fills in the day of the next sale.
func NextSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).
			WithoutTime().
			Default(time.Date(2027, time.November, 26, 0, 0, 0, 0, time.UTC)),
	)
}

```

If the value isn't known until someone opens the form, pass a function to `DefaultFunc`:

```go title="admin/orders.go"

// PhoneOrderForm fills in the time of the call.
func PhoneOrderForm(o *models.Order) *form.Form {
	return form.New(
		// A phone order is placed as the call ends.
		form.NewDateTimePicker(&o.PlacedAt).DefaultFunc(func(ctx context.Context) (time.Time, error) {
			return date.Now(ctx).UTC(), nil
		}),
	)
}

```

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Picking a time of day

When there is no date at all, use a time picker. A time of day has no time zone, so everyone sees the same time:

```go title="admin/orders.go" preview="A Deliver after input holding 06:30:00 PM, with help text below."

// DeliveryTimeForm asks when the customer is home.
func DeliveryTimeForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).
			HelperText("When the customer is home to take the parcel."),
	)
}

```

The field is a `string` or a `*string`. Halogen saves the time as text such as `18:30:00`.

### Setting the opening hours

The `MinTime` and `MaxTime` methods set the earliest and latest times, and your team may choose both of them. Together with `MinutesStep`, they give a short list:

```go title="admin/orders.go" preview="An open list of times every 30 minutes, starting at 08:00 AM."

// CourierHoursForm offers the half hours that couriers work.
func CourierHoursForm(o *models.Order) *form.Form {
	return form.New(
		// Couriers deliver from 8 am to 8 pm.
		form.NewTimePicker(&o.DeliverAfter).MinTime("08:00").MaxTime("20:00").MinutesStep(30),
	)
}

```

The step goes from 1 to 59 minutes, and no time in the list has seconds. You may also use the step alone, which lists the whole day:

```go title="admin/orders.go"

// QuarterHoursForm offers every quarter hour.
func QuarterHoursForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).MinutesStep(15),
	)
}

```

### Hiding the time's seconds

By default, a time picker shows seconds too. You may leave them out using `WithoutSeconds`:

```go title="admin/orders.go" preview="A Deliver after input whose time reads 06:30 PM, without seconds."

// WholeMinutesForm picks hours and minutes.
func WholeMinutesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).WithoutSeconds(),
	)
}

```

If your panel's defaults hide the seconds, `Seconds` shows them again:

```go title="admin/orders.go"

// SecondsForm shows the seconds, whatever the panel hides.
func SecondsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).Seconds(),
	)
}

```

### Using the browser's time input

You may use the time input that comes with the browser or phone by calling `Native`:

```go title="admin/orders.go" preview="A Deliver after input drawn by the browser, holding 18:30."

// NativeTimeForm uses the browser's own input.
func NativeTimeForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).WithoutSeconds().Native(),
	)
}

```

### Setting a default time

You may start the create page with a time using `Default`:

```go title="admin/orders.go" preview="A Deliver after input filled with 05:00:00 PM on the create page."

// AfterWorkForm starts at the end of the working day.
func AfterWorkForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).Default("17:00"),
	)
}

```

If the time depends on who opens the form, pass a function to `DefaultFunc`.

## Available methods

The pickers also have the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Date and time | `NewDateTimePicker` | Pick a date and a time. |
| Date alone | `NewDatePicker`, `WithoutTime` | Pick a date without a time. |
| Seconds | `WithoutSeconds`, `Seconds` | Hide the seconds, or show them again. |
| Time zone | `Timezone` | Show the moment on another clock. |
| Local time | `WithoutTimezone` | Keep the time as it reads everywhere. |
| Dates | `MinDate`, `MaxDate`, `DisabledDates` | Limit the dates on offer. |
| Relative dates | `AfterDate`, `BeforeDate` | Compare with today or now. |
| Other pickers | `After`, `AfterOrEqual`, `Before`, `BeforeOrEqual` | Compare with another field. |
| Intervals | `MinutesStep` | Offer the times at a step of minutes. |
| First weekday | `FirstDayOfWeek` | Choose the calendar's first column. |
| Icons | `PrefixIcon`, `SuffixIcon` | Show an icon before or after the date. |
| Browser input | `Native` | Use the browser's own picker. |
| Initial value | `Default`, `DefaultFunc` | Prefill the create page. |

A time picker has these methods of its own:

| Option | Method | Does |
|---|---|---|
| Time of day | `NewTimePicker` | Pick a time without a date. |
| Seconds | `WithoutSeconds`, `Seconds` | Hide the seconds, or show them again. |
| Times | `MinTime`, `MaxTime` | Set the earliest and latest times. |
| Interval | `MinutesStep` | List a time every few minutes. |
| Browser input | `Native` | Use the browser's own input. |
| Initial value | `Default`, `DefaultFunc` | Prefill the create page. |
