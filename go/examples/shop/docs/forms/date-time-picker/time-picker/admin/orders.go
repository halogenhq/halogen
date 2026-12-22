// Package admin holds the samples of docs/forms/date-time-picker.md.
package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/date-time-picker/time-picker-1

// DeliveryTimeForm asks when the customer is home.
func DeliveryTimeForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).
			HelperText("When the customer is home to take the parcel."),
	)
}

//#endregion forms/date-time-picker/time-picker-1

//#region forms/date-time-picker/time-picker-4

// WholeMinutesForm picks hours and minutes.
func WholeMinutesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).WithoutSeconds(),
	)
}

//#endregion forms/date-time-picker/time-picker-4

//#region forms/date-time-picker/time-picker-5

// SecondsForm shows the seconds, whatever the panel hides.
func SecondsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).Seconds(),
	)
}

//#endregion forms/date-time-picker/time-picker-5

//#region forms/date-time-picker/time-picker-6

// QuarterHoursForm offers every quarter hour.
func QuarterHoursForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).MinutesStep(15),
	)
}

//#endregion forms/date-time-picker/time-picker-6

//#region forms/date-time-picker/time-picker-bounds

// CourierHoursForm offers the half hours that couriers work.
func CourierHoursForm(o *models.Order) *form.Form {
	return form.New(
		// Couriers deliver from 8 am to 8 pm.
		form.NewTimePicker(&o.DeliverAfter).MinTime("08:00").MaxTime("20:00").MinutesStep(30),
	)
}

//#endregion forms/date-time-picker/time-picker-bounds

//#region forms/date-time-picker/time-picker-7

// NativeTimeForm uses the browser's own input.
func NativeTimeForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).WithoutSeconds().Native(),
	)
}

//#endregion forms/date-time-picker/time-picker-7

//#region forms/date-time-picker/time-picker-3

// AfterWorkForm starts at the end of the working day.
func AfterWorkForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).Default("17:00"),
	)
}

//#endregion forms/date-time-picker/time-picker-3
