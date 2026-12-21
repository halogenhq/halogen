// Package admin holds the forms/date-time-picker examples for Go Shop.
package admin

//#region forms/date-time-picker/time-picker-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders returns the shop's order resource.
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
				form.NewTextInput(&o.Number).Required().MaxLength(20).Unique(),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name").Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
				form.NewTimePicker(&o.DeliverAfter).MinTime("08:00").MaxTime("20:00").MinutesStep(30).
					HelperText("When the customer is home to take the parcel."),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion forms/date-time-picker/time-picker-1

//#region forms/date-time-picker/time-picker-3

// AfterWork builds the order form.
func AfterWork(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).Default("17:00"),
	)
}

//#endregion forms/date-time-picker/time-picker-3

//#region forms/date-time-picker/time-picker-4

// WholeMinutes builds the order form.
func WholeMinutes(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).WithoutSeconds(),
	)
}

//#endregion forms/date-time-picker/time-picker-4

//#region forms/date-time-picker/time-picker-5

// WithSeconds builds the order form.
func WithSeconds(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).Seconds(),
	)
}

//#endregion forms/date-time-picker/time-picker-5

//#region forms/date-time-picker/time-picker-6

// QuarterHours builds the order form.
func QuarterHours(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).MinutesStep(15),
	)
}

//#endregion forms/date-time-picker/time-picker-6

//#region forms/date-time-picker/time-picker-7

// NativeTime builds the order form.
func NativeTime(o *models.Order) *form.Form {
	return form.New(
		form.NewTimePicker(&o.DeliverAfter).WithoutSeconds().Native(),
	)
}

//#endregion forms/date-time-picker/time-picker-7

var panels = halogen.For[models.User]()
