// Package admin holds the samples of docs/forms/date-time-picker.md.
package admin

import (
	"context"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/date-time-picker/1

// ShippedAtForm picks when the order left the warehouse.
func ShippedAtForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt),
	)
}

//#endregion forms/date-time-picker/1

//#region forms/date-time-picker/3

// BirthdayForm picks a birthday.
func BirthdayForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewDatePicker(&c.Birthday).HelperText("The shop sends a coupon on the day."),
	)
}

//#endregion forms/date-time-picker/3

//#region forms/date-time-picker/without-time

// SaleDayForm picks the day the sale starts.
func SaleDayForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).WithoutTime(),
	)
}

//#endregion forms/date-time-picker/without-time

//#region forms/date-time-picker/6

// WarehouseForm picks the time on the warehouse's clock.
func WarehouseForm(o *models.Order) *form.Form {
	return form.New(
		// The warehouse hands parcels to the carrier on Chicago time.
		form.NewDateTimePicker(&o.ShippedAt).Timezone("America/Chicago"),
	)
}

//#endregion forms/date-time-picker/6

//#region forms/date-time-picker/wall-time

// PickupInput is when a customer collects an order at the counter.
type PickupInput struct {
	CollectAt time.Time `json:"collect_at"`
}

// PickupFields take the local time of a pickup.
func PickupFields(in *PickupInput) []form.Component {
	return []form.Component{form.NewDateTimePicker(&in.CollectAt).WithoutTimezone().Required()}
}

//#endregion forms/date-time-picker/wall-time

//#region forms/date-time-picker/without-seconds

// WholeMinutesForm picks hours and minutes.
func WholeMinutesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).WithoutSeconds(),
	)
}

//#endregion forms/date-time-picker/without-seconds

//#region forms/date-time-picker/seconds

// SecondsForm shows the seconds, whatever the panel hides.
func SecondsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).Seconds(),
	)
}

//#endregion forms/date-time-picker/seconds

//#region forms/date-time-picker/7

// NovemberSaleForm starts the sale in November.
func NovemberSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).
			MinDate(date.Date{Year: 2026, Month: time.November, Day: 1}).
			MaxDate(date.Date{Year: 2026, Month: time.November, Day: 30}),
	)
}

//#endregion forms/date-time-picker/7

//#region forms/date-time-picker/10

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

//#endregion forms/date-time-picker/10

//#region forms/date-time-picker/8

// FutureSaleForm starts the sale in the future.
func FutureSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).AfterDate(form.RelativeDateNow),
	)
}

//#endregion forms/date-time-picker/8

//#region forms/date-time-picker/before-date

// PastOrderForm takes an order that was already placed.
func PastOrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.PlacedAt).BeforeDate(form.RelativeDateNow),
	)
}

//#endregion forms/date-time-picker/before-date

//#region forms/date-time-picker/9

// SaleDatesForm ends the sale no earlier than it starts.
func SaleDatesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt),
		form.NewDateTimePicker(&p.SaleEndsAt).AfterOrEqual(&p.SaleStartsAt),
	)
}

//#endregion forms/date-time-picker/9

//#region forms/date-time-picker/before

// SaleBeforeForm starts the sale before it ends.
func SaleBeforeForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).Before(&p.SaleEndsAt),
		form.NewDateTimePicker(&p.SaleEndsAt),
	)
}

//#endregion forms/date-time-picker/before

//#region forms/date-time-picker/11

// QuarterHoursForm starts the sale on a quarter hour.
func QuarterHoursForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).MinutesStep(15),
	)
}

//#endregion forms/date-time-picker/11

//#region forms/date-time-picker/hours-step

// CollectionTimesForm picks one of the carrier's collection times.
func CollectionTimesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).HoursStep(2).MinutesStep(30),
	)
}

//#endregion forms/date-time-picker/hours-step

//#region forms/date-time-picker/seconds-step

// QuarterMinutesForm takes a quarter of a minute.
func QuarterMinutesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).SecondsStep(15),
	)
}

//#endregion forms/date-time-picker/seconds-step

//#region forms/date-time-picker/12

// WorkingWeekForm starts the calendar's weeks on Monday.
func WorkingWeekForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).FirstDayOfWeek(time.Monday),
	)
}

//#endregion forms/date-time-picker/12

//#region forms/date-time-picker/focused-date

// BlackFridayForm opens an empty calendar on Black Friday.
func BlackFridayForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).
			DefaultFocusedDate(date.Date{Year: 2026, Month: time.November, Day: 27}),
	)
}

//#endregion forms/date-time-picker/focused-date

//#region forms/date-time-picker/without-closing

// OpenCalendarForm keeps the calendar open after a choice.
func OpenCalendarForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).WithoutClosingOnDateSelection(),
	)
}

//#endregion forms/date-time-picker/without-closing

//#region forms/date-time-picker/prefix-icon

// ShippedIconForm shows a truck before the date.
func ShippedIconForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).PrefixIcon(schema.IconTruck),
	)
}

//#endregion forms/date-time-picker/prefix-icon

//#region forms/date-time-picker/suffix-icon

// ShippedSuffixForm shows a truck after the date.
func ShippedSuffixForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).SuffixIcon(schema.IconTruck),
	)
}

//#endregion forms/date-time-picker/suffix-icon

//#region forms/date-time-picker/native

// NativeForm uses the browser's own input.
func NativeForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).Native(),
	)
}

//#endregion forms/date-time-picker/native

//#region forms/date-time-picker/4

// NextSaleForm fills in the day of the next sale.
func NextSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).
			WithoutTime().
			Default(time.Date(2027, time.November, 26, 0, 0, 0, 0, time.UTC)),
	)
}

//#endregion forms/date-time-picker/4

//#region forms/date-time-picker/5

// PhoneOrderForm fills in the time of the call.
func PhoneOrderForm(o *models.Order) *form.Form {
	return form.New(
		// A phone order is placed as the call ends.
		form.NewDateTimePicker(&o.PlacedAt).DefaultFunc(func(ctx context.Context) (time.Time, error) {
			return date.Now(ctx).UTC(), nil
		}),
	)
}

//#endregion forms/date-time-picker/5
