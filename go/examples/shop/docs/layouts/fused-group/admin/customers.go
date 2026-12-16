// Package admin holds the customers of the Go edition's page "FusedGroup"
// (docs/go/layouts/fused-group.md).
package admin

//#region layouts/fused-group/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers writes each address's postal code and city in one control.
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
					Schema(func(a *models.Address) []form.Component {
						return []form.Component{
							form.NewTextInput(&a.Label).Required().MaxLength(50),
							form.NewTextInput(&a.Street).Required(),
							form.NewFusedGroup("Postal code and city").Columns(3).Schema(
								form.NewTextInput(&a.PostalCode).MaxLength(20),
								form.NewTextInput(&a.City).
									Required().
									MaxLength(100).
									ColumnSpan(2),
							),
							form.NewTextInput(&a.Country).Required().MaxLength(100),
						}
					}).
					ItemLabel(func(a *models.Address) *string { return &a.Label }),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion layouts/fused-group/1

var panels = halogen.For[models.User]()
