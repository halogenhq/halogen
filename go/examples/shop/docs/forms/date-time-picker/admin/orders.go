// Package admin holds the forms/date-time-picker examples for Go Shop.
package admin

//#region forms/date-time-picker/1
import (
	"context"
	"time"

	"go.laravel.com/date"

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
				form.NewDateTimePicker(&o.PlacedAt).Required().BeforeDate(form.RelativeDateNow),
				form.NewDateTimePicker(&o.ShippedAt).AfterOrEqual(&o.PlacedAt),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.PlacedAt).DateTime().Sortable())
		})
}

//#endregion forms/date-time-picker/1

//#region forms/date-time-picker/3

// Birthday builds the customer form.
func Birthday(c *models.Customer) *form.Form {
	return form.New(
		form.NewDatePicker(&c.Birthday).HelperText("The shop sends a coupon on the day."),
	)
}

//#endregion forms/date-time-picker/3

//#region forms/date-time-picker/4

// SaleDay builds the product form.
func SaleDay(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).WithoutTime().Default(time.Date(2027, time.November, 26, 0, 0, 0, 0, time.UTC)),
	)
}

//#endregion forms/date-time-picker/4

//#region forms/date-time-picker/5

// PhoneOrder builds the order form.
func PhoneOrder(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.PlacedAt).DefaultFunc(func(ctx context.Context) (time.Time, error) {
			return date.Now(ctx).UTC(), nil
		}),
	)
}

//#endregion forms/date-time-picker/5

//#region forms/date-time-picker/6

// Warehouse builds the order form.
func Warehouse(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).Timezone("America/Chicago"),
	)
}

//#endregion forms/date-time-picker/6

//#region forms/date-time-picker/7

// SinceOpening builds the order form.
func SinceOpening(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.PlacedAt).MinDate(date.Date{Year: 2024, Month: time.March, Day: 1}),
	)
}

//#endregion forms/date-time-picker/7

//#region forms/date-time-picker/8

// FutureSale builds the product form.
func FutureSale(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).AfterDate(form.RelativeDateNow),
	)
}

//#endregion forms/date-time-picker/8

//#region forms/date-time-picker/9

// SaleDates builds the product form.
func SaleDates(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt),
		form.NewDateTimePicker(&p.SaleEndsAt).AfterOrEqual(&p.SaleStartsAt),
	)
}

//#endregion forms/date-time-picker/9

//#region forms/date-time-picker/10

// CarrierHolidays builds the order form.
func CarrierHolidays(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).DisabledDates(
			date.Date{Year: 2026, Month: time.December, Day: 25},
			date.Date{Year: 2027, Month: time.January, Day: 1},
		),
	)
}

//#endregion forms/date-time-picker/10

//#region forms/date-time-picker/11

// QuarterHours builds the product form.
func QuarterHours(p *models.Product) *form.Form {
	return form.New(
		form.NewDateTimePicker(&p.SaleStartsAt).MinutesStep(15),
	)
}

//#endregion forms/date-time-picker/11

//#region forms/date-time-picker/12

// WorkingWeek builds the order form.
func WorkingWeek(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).FirstDayOfWeek(time.Monday),
	)
}

//#endregion forms/date-time-picker/12

var panels = halogen.For[models.User]()
