package admin

//#region resources/lifecycle-hooks/replacing-writes-2
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers erases a customer's personal data and keeps the row that their
// orders point to.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		DeleteRecordFunc(func(ctx context.Context, customer *models.Customer) error {
			return model.Update(ctx, customer, db.Values{
				"name":  "Erased customer",
				"email": fmt.Sprintf("erased-%d@shop.invalid", customer.ID),
				"phone": nil,
			})
		}).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Sortable().Searchable())
		})
}

//#endregion resources/lifecycle-hooks/replacing-writes-2
