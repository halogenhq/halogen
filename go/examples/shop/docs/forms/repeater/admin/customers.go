// Package admin holds the samples of the Go edition's page "Repeater"
// (docs/go/forms/repeater.md).
package admin

//#region forms/repeater/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the people who buy from the shop, with the addresses that
// their orders ship to.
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
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
				form.NewRepeater(&c.Addresses).
					Columns(2).
					Schema(func(a *models.Address) []form.Component {
						return []form.Component{
							form.NewTextInput(&a.Label).Required().MaxLength(50),
							// One address at most is the primary.
							form.NewToggle(&a.Primary).Distinct(),
							form.NewTextInput(&a.Street).Required().ColumnSpanFull(),
							form.NewTextInput(&a.PostalCode).MaxLength(20),
							form.NewTextInput(&a.City).Required().MaxLength(100),
							form.NewTextInput(&a.Country).Required().MaxLength(100),
						}
					}).
					ItemLabel(func(a *models.Address) *string { return &a.Label }).
					AddActionLabel("Add address").
					MaxItems(5).
					Collapsible().
					ColumnSpanFull(),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion forms/repeater/1

var panels = halogen.For[models.User]()
