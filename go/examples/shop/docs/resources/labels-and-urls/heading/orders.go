// Package admin holds the orders resource that words its own page
// headings, of the Go edition's page "Set labels, URLs and navigation"
// (docs/go/resources/labels-and-urls.md).
package admin

//#region resources/labels-and-urls/6
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders says on its list when the team ships, and on a shipped order's
// edit page that it has left.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		PageHeadingFunc(func(_ context.Context, page halogen.RecordLessPage, _ *models.User) (schema.PageHeading, error) {
			if page != halogen.RecordLessPageIndex {
				return schema.PageHeading{}, nil
			}

			return schema.PageHeading{Subheading: new("Paid orders ship within two working days.")}, nil
		}).
		RecordHeadingFunc(func(_ context.Context, operation schema.Operation, _ *models.User, order *models.Order) (schema.PageHeading, error) {
			if operation != schema.OperationEdit || order.Status != models.OrderStatusShipped {
				return schema.PageHeading{}, nil
			}

			return schema.PageHeading{Subheading: new("This order has shipped: a change reaches the customer's receipt only.")}, nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion resources/labels-and-urls/6

var panels = halogen.For[models.User]()
