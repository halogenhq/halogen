// Package admin holds the placed actions of the Go edition's page "Place
// actions on pages" (docs/go/actions/placing-actions.md).
package admin

//#region actions/placing-actions/1
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Orders ships an order from its row, beside a menu that opens its customer
// in customers, the panel's customers resource, and edits or deletes it.
func Orders(customers *halogen.Resource[models.Customer, models.User]) *halogen.Resource[models.Order, models.User] {
	openCustomer := action.NewURLAction[models.Order]("Open customer").
		Icon(schema.IconUser).
		URLFunc(func(ctx context.Context, order *models.Order) (string, error) {
			return customers.EditURL(ctx, &models.Customer{ID: order.CustomerID})
		})

	return orders().RecordActions(
		action.NewActionGroup(action.NewRecordAction(MarkAsShipped{})).ButtonGroup(),
		action.NewActionGroup(
			action.NewActionGroup(openCustomer).Label("Customer"),
			action.NewEditAction(),
			action.NewDeleteAction(),
		),
	)
}

//#endregion actions/placing-actions/1
