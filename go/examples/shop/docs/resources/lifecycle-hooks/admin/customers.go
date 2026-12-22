// Package admin holds the samples of the page "Lifecycle hooks and writes"
// (docs/resources/lifecycle-hooks.md) that a panel's package holds.
package admin

//#region resources/lifecycle-hooks/1
import (
	"context"
	"net/http"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers keeps a customer whose order hasn't shipped yet, so that the
// order keeps its address.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny:     policies.ViewAnyCustomers,
			Create:      policies.CreateCustomer,
			Update:      policies.UpdateCustomer,
			Delete:      policies.DeleteCustomer,
			Restore:     policies.RestoreCustomer,
			ForceDelete: policies.ForceDeleteCustomer,
		}).
		SoftDeletes(func(c *models.Customer) **time.Time { return &c.DeletedAt }).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		BeforeDelete(keepOpenOrders).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Sortable().Searchable())
		})
}

func keepOpenOrders(ctx context.Context, customer *models.Customer) error {
	open, err := model.Query[models.Order]().
		WhereEq("customer_id", customer.ID).
		WhereIn("status", []models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing}).
		Count(ctx)
	if err != nil {
		return err
	}
	if open > 0 {
		return web.Errorf(http.StatusConflict, "%s has %d orders to ship. Ship or cancel them first.", customer.Name, open)
	}

	return nil
}

//#endregion resources/lifecycle-hooks/1

var panels = halogen.For[models.User]()
