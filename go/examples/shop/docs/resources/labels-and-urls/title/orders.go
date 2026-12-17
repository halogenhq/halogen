// Package admin holds the orders resource whose titles name the customer,
// of the Go edition's page "Set labels, URLs and navigation"
// (docs/go/resources/labels-and-urls.md).
package admin

//#region resources/labels-and-urls/5
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders reads each order with its customer, whom its title names: "Order
// #10263 for Olivia Martin".
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Order], _ *models.User) *model.Builder[models.Order] {
			return query.With("customer")
		}).
		RecordTitleFunc(func(_ context.Context, o *models.Order) string {
			if o.Customer == nil {
				return "Order #" + o.Number
			}

			return "Order #" + o.Number + " for " + o.Customer.Name
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion resources/labels-and-urls/5

var panels = halogen.For[models.User]()
