package admin

//#region forms/repeater/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers writes the addresses that a customer ships to.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewRepeater(&c.Addresses).Schema(addressFields),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name))
		})
}

func addressFields(a *models.Address) []form.Component {
	return []form.Component{
		form.NewTextInput(&a.Label).Required(),
		form.NewTextInput(&a.Street).Required(),
		form.NewTextInput(&a.City).Required(),
		form.NewTextInput(&a.Country).Required(),
	}
}

//#endregion forms/repeater/1

var panels = halogen.For[models.User]()
