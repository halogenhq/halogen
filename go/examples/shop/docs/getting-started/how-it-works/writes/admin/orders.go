// Package admin holds the orders resource of the page "The life of a write"
// (docs/getting-started/how-it-works.md), whose hook keeps a shipped order from being
// deleted.
package admin

//#region getting-started/how-it-works/writes-1
import (
	"context"
	"net/http"

	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders keeps an order that left the warehouse on the books: the user
// cancels it instead.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		BeforeDelete(func(_ context.Context, order *models.Order) error {
			if !order.Status.IsOpen() {
				return web.Errorf(http.StatusConflict, "Order #%s has shipped. Cancel it instead.", order.Number)
			}
			return nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion getting-started/how-it-works/writes-1

var panels = halogen.For[models.User]()
