// Package admin holds the customer change over fixed choices of the Go
// edition's page "Ask for input in a modal" (docs/go/actions/modals.md).
package admin

//#region actions/modals/3
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ChangeCustomerInput is the customer that an order moves to.
type ChangeCustomerInput struct {
	CustomerID int64 `json:"customer_id"`
}

// ChangeCustomer moves an order to one of three customers.
type ChangeCustomer struct{}

// Definition lists the customers that an order may move to.
func (ChangeCustomer) Definition(d *action.Definition[models.Order, ChangeCustomerInput]) *action.Definition[models.Order, ChangeCustomerInput] {
	return d.Icon(schema.IconUserPen).
		Schema(func(in *ChangeCustomerInput) []form.Component {
			return []form.Component{
				form.NewSelect(&in.CustomerID).
					Label("Customer").
					Options(
						form.Option("2", "Ethan Carter"),
						form.Option("3", "Poppy Turner"),
						form.Option("9", "Hugo Fontaine"),
					).
					Required(),
			}
		}).
		ModalHeading("Move order").
		ModalDescription("The order, its items and its total go to this customer.").
		ModalWidth(schema.WidthMD)
}

// Authorize checks whether the team member can change this order.
func (ChangeCustomer) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle moves the order to the chosen customer.
func (ChangeCustomer) Handle(ctx context.Context, order *models.Order, _ *models.User, input ChangeCustomerInput) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"customer_id": input.CustomerID}); err != nil {
		return nil, err
	}

	return action.Success("Customer changed."), nil
}

//#endregion actions/modals/3
