// Package admin holds the samples of the Go edition's page "Slider"
// (docs/go/forms/slider.md) that a panel's package holds.
package admin

//#region forms/slider/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the people who buy from the shop, whose form slides the
// discount a loyal customer takes off every order.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
				form.NewSlider(&c.Discount).
					MaxValue(30).
					Step(5).
					HelperText("Percent off every order the customer places."),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion forms/slider/1

//#region forms/slider/3

// DiscountForm bounds a customer's discount from 0 to 30 percent.
func DiscountForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSlider(&c.Discount).MinValue(0).MaxValue(30),
	)
}

//#endregion forms/slider/3

var panels = halogen.For[models.User]()
