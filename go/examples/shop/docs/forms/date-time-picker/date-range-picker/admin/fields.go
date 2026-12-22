package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/date-time-picker/date-range-picker-3

// SaleWindowForm names the sale's range "Sale window".
func SaleWindowForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Label("Sale window"),
	)
}

//#endregion forms/date-time-picker/date-range-picker-3

//#region forms/date-time-picker/date-range-picker-4

// SaleForm says under the sale's range what it sets.
func SaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			Label("Sale").
			HelperText("The store shows the sale price between these times."),
	)
}

//#endregion forms/date-time-picker/date-range-picker-4

//#region forms/date-time-picker/date-range-picker-end-labels

// SaleEndsForm names each end of the sale's range.
func SaleEndsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			Label("Sale").
			StartLabel("Starts").
			EndLabel("Ends"),
	)
}

//#endregion forms/date-time-picker/date-range-picker-end-labels

//#region forms/date-time-picker/date-range-picker-5

// RequiredSaleForm requires both ends of the sale.
func RequiredSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Required(),
	)
}

//#endregion forms/date-time-picker/date-range-picker-5

//#region forms/date-time-picker/date-range-picker-6

// SaleDaysForm runs the sale from one day to another, without times.
func SaleDaysForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).WithoutTime(),
	)
}

//#endregion forms/date-time-picker/date-range-picker-6

//#region forms/date-time-picker/date-range-picker-7

// SaleMinutesForm picks the sale's ends to the minute.
func SaleMinutesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).WithoutSeconds(),
	)
}

//#endregion forms/date-time-picker/date-range-picker-7

//#region forms/date-time-picker/date-range-picker-8

// SaleSecondsForm shows the sale's seconds, whatever the panel's form
// defaults say.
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
		// Black Friday runs on New York time, wherever the admin who sets it up works.
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).Timezone("America/New_York"),
	)
}

//#endregion forms/date-time-picker/date-range-picker-9

//#region forms/date-time-picker/date-range-picker-10

// UpcomingSaleForm starts the sale at a moment to come.
func UpcomingSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).AfterDate(form.RelativeDateNow),
	)
}

//#endregion forms/date-time-picker/date-range-picker-10

//#region forms/date-time-picker/date-range-picker-11

// QuarterMinuteSaleForm starts and ends the sale on a quarter of a minute.
func QuarterMinuteSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).SecondsStep(15),
	)
}

//#endregion forms/date-time-picker/date-range-picker-11

//#region forms/date-time-picker/date-range-picker-12

// PricedSaleForm shows the sale's range once it has a price.
func PricedSaleForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.SalePrice).Prefix("$"),
		form.NewDateRangePicker(&p.SaleStartsAt, &p.SaleEndsAt).
			VisibleWhen(form.Field(&p.SalePrice).Filled()),
	)
}

//#endregion forms/date-time-picker/date-range-picker-12
