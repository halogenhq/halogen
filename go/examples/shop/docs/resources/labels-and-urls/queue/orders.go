// Package admin holds the orders registered twice, every order and the
// packing queue, of the Go edition's page "Set labels, URLs and navigation"
// (docs/go/resources/labels-and-urls.md).
package admin

//#region resources/labels-and-urls/7
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is every order.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Sortable().Searchable())
		})
}

// PackingQueue is the orders paid for and waiting to be packed, at
// packing-queue, which no order starts in.
func PackingQueue(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.Order, models.User] {
	return orders.Clone().
		Slug("packing-queue").
		PluralModelLabel("orders to pack").
		NavigationLabel("Packing queue").
		WithoutCreatePage().
		QueryFunc(func(_ context.Context, query *model.Builder[models.Order], _ *models.User) *model.Builder[models.Order] {
			return query.WhereEq("status", models.OrderStatusProcessing)
		})
}

//#endregion resources/labels-and-urls/7

var panels = halogen.For[models.User]()
