// Package admin holds the samples of the Go edition's page "Authorize a
// resource" (docs/go/resources/authorization.md).
package admin

//#region resources/authorization/2
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lets the whole team set an order's status, but only an admin
// cancels one.
func Orders() *halogen.Resource[models.Order, models.User] {
	return halogen.NewResource[models.Order, models.User]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).Required())
		}).
		RulesFunc(func(o *models.Order) *models.OrderStatus { return &o.Status }, cancelledByAdmins).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// cancelledByAdmins keeps the staff from cancelling an order.
func cancelledByAdmins(ctx context.Context, _ *models.Order) ([]validation.Rule, error) {
	if auth.User[models.User](ctx).Role == models.RoleAdmin {
		return nil, nil
	}

	return []validation.Rule{rule.NotIn(models.OrderStatusCancelled)}, nil
}

//#endregion resources/authorization/2
