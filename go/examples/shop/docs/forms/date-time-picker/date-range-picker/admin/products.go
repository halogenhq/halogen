// Package admin holds the samples of docs/forms/date-range-picker.md.
package admin

import (
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/date-time-picker/date-range-picker-1

// SalePeriodForm picks when the sale starts and ends.
func SalePeriodForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt),
	)
}

//#endregion forms/date-time-picker/date-range-picker-1

//#region forms/date-time-picker/date-range-picker-3

// SaleWindowForm names the whole range.
func SaleWindowForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Label("Sale window"),
	)
}

//#endregion forms/date-time-picker/date-range-picker-3

//#region forms/date-time-picker/date-range-picker-end-labels

// SaleEndsForm names each end of the range.
func SaleEndsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			Label("Sale").
			StartLabel("Starts").
			EndLabel("Ends"),
	)
}

//#endregion forms/date-time-picker/date-range-picker-end-labels

//#region forms/date-time-picker/date-range-picker-4

// SaleHelpForm says what the range sets.
func SaleHelpForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			Label("Sale").
			HelperText("The store shows the sale price between these times."),
	)
}

//#endregion forms/date-time-picker/date-range-picker-4

//#region forms/date-time-picker/date-range-picker-5

// RequiredSaleForm requires both ends.
func RequiredSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Required(),
	)
}

//#endregion forms/date-time-picker/date-range-picker-5

//#region forms/date-time-picker/date-range-picker-6

// SaleDaysForm runs the sale from one day to another.
func SaleDaysForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).WithoutTime(),
	)
}

//#endregion forms/date-time-picker/date-range-picker-6

//#region forms/date-time-picker/date-range-picker-7

// SaleMinutesForm picks both ends to the minute.
func SaleMinutesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).WithoutSeconds(),
	)
}

//#endregion forms/date-time-picker/date-range-picker-7

//#region forms/date-time-picker/date-range-picker-8

// SaleSecondsForm shows the seconds, whatever the panel hides.
func SaleSecondsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Seconds(),
	)
}

//#endregion forms/date-time-picker/date-range-picker-8

//#region forms/date-time-picker/date-range-picker-9

// NewYorkSaleForm picks the sale on New York time.
func NewYorkSaleForm(p *models.Product) *form.Form {
	return form.New(
		// Black Friday runs on New York time, wherever your team works.
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Timezone("America/New_York"),
	)
}

//#endregion forms/date-time-picker/date-range-picker-9

//#region forms/date-time-picker/date-range-picker-limits

// NovemberSaleForm keeps the sale in November, off Thanksgiving.
func NovemberSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			MinDate(date.Date{Year: 2026, Month: time.November, Day: 1}).
			MaxDate(date.Date{Year: 2026, Month: time.November, Day: 30}).
			DisabledDates(date.Date{Year: 2026, Month: time.November, Day: 26}),
	)
}

//#endregion forms/date-time-picker/date-range-picker-limits

//#region forms/date-time-picker/date-range-picker-10

// UpcomingSaleForm starts the sale in the future.
func UpcomingSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).AfterDate(form.RelativeDateNow),
	)
}

//#endregion forms/date-time-picker/date-range-picker-10

//#region forms/date-time-picker/date-range-picker-minutes-step

// QuarterHourSaleForm starts and ends the sale on a quarter hour.
func QuarterHourSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).MinutesStep(15),
	)
}

//#endregion forms/date-time-picker/date-range-picker-minutes-step

//#region forms/date-time-picker/date-range-picker-11

// SteppedSaleForm steps the hours and the seconds.
func SteppedSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).HoursStep(6).SecondsStep(15),
	)
}

//#endregion forms/date-time-picker/date-range-picker-11

//#region forms/date-time-picker/date-range-picker-calendar

// SaleCalendarForm opens the calendar on Valentine's Day.
func SaleCalendarForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			FirstDayOfWeek(time.Monday).
			DefaultFocusedDate(date.Date{Year: 2027, Month: time.February, Day: 14}),
	)
}

//#endregion forms/date-time-picker/date-range-picker-calendar

//#region forms/date-time-picker/date-range-picker-12

// PricedSaleForm shows the range once the sale has a price.
func PricedSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			VisibleWhen(form.Field(&p.SalePrice).Filled()),
	)
}

//#endregion forms/date-time-picker/date-range-picker-12
