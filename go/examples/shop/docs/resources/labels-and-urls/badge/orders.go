// Package admin holds the orders resource that counts the orders waiting to
// be packed beside its item, of the Go edition's page "Set labels, URLs and
// navigation" (docs/go/resources/labels-and-urls.md).
package admin

//#region resources/labels-and-urls/4
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders counts the orders that are paid for and wait to be packed beside
// its item, when there are any.
func Orders() *halogen.Resource[models.Order, models.User] {
	orders := panels.NewResource[models.Order]()

	return orders.
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		NavigationBadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
			scoped, err := orders.ScopedQuery(ctx)
			if err != nil {
				return nil, err
			}
			waiting, err := scoped.WhereEq("status", models.OrderStatusProcessing).Count(ctx)
			if err != nil || waiting == 0 {
				return nil, err
			}

			return &schema.NavigationBadge{Label: strconv.Itoa(waiting), Color: schema.ColorWarning}, nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion resources/labels-and-urls/4

var panels = halogen.For[models.User]()
