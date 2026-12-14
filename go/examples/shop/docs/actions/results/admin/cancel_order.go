// Package admin holds the actions of the Go edition's page "Return an
// action's result" (docs/go/actions/results.md).
package admin

//#region actions/results/1
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// CancelOrder calls off an order and offers the customer's page, to tell
// them why. Customers is the panel's customers resource.
type CancelOrder struct {
	Customers *halogen.Resource[models.Customer, models.User]
}

func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.RequiresConfirmation()
}

func (CancelOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

func (c CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}
	customer, err := model.Query[models.Customer]().WhereEq("id", order.CustomerID).First(ctx)
	if err != nil {
		return nil, err
	}
	url, err := c.Customers.EditURL(ctx, &customer)
	if err != nil {
		return nil, err
	}

	return action.Notify(halogen.NewNotification("Order #" + order.Number + " cancelled.").
		Status(schema.StatusSuccess).
		Body("Let the customer know why.").
		Persistent().
		Actions(halogen.NewNotificationAction("Open customer").URL(url))), nil
}

//#endregion actions/results/1
