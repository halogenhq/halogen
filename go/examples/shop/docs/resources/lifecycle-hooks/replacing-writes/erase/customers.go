// Package admin holds the customers resource of the page "Lifecycle hooks and
// writes" (docs/resources/lifecycle-hooks.md) whose Delete buttons erase a
// customer rather than deleting them.
package admin

//#region resources/lifecycle-hooks/replacing-writes-3
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers erases a customer from the Delete of a row and of the edit page, and
// deletes the customers of a selection.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		RecordActions(action.NewActionGroup(
			action.NewEditAction(),
			action.NewDeleteAction().DeleteFunc(erase),
		)).
		EditHeaderActions(
			action.NewViewAction(),
			action.NewDeleteAction().DeleteFunc(erase),
		).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Sortable().Searchable())
		})
}

func erase(ctx context.Context, customer *models.Customer) error {
	return model.Update(ctx, customer, db.Values{
		"name":  "Erased customer",
		"email": fmt.Sprintf("erased-%d@shop.invalid", customer.ID),
		"phone": nil,
	})
}

//#endregion resources/lifecycle-hooks/replacing-writes-3

var panels = halogen.For[models.User]()
