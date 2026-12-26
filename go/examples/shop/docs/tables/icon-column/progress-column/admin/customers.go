package admin

//#region tables/sparkline-column/1
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers draws the orders of each customer.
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
				form.NewTextInput(&c.Name).Required(),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
				table.NewSparklineColumn(&c.Orders, func(o *models.Order) *time.Time { return &o.PlacedAt }).
					Per(schema.IntervalMonth).
					Last(12).
					Label("Orders per month"),
			)
		})
}

//#endregion tables/sparkline-column/1
