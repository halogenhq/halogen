package admin

//#region actions/modals/2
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
	CustomerID int64            `json:"customer_id"`
	Customer   *models.Customer `json:"customer,omitzero" model:"belongs_to"`
}

// ChangeCustomer moves an order to another customer, chosen among those that
// the order form's customer select offers.
type ChangeCustomer struct{}

// Definition opens on the order's current customer.
func (ChangeCustomer) Definition(d *action.Definition[models.Order, ChangeCustomerInput]) *action.Definition[models.Order, ChangeCustomerInput] {
	return d.Icon(schema.IconUserPen).
		Schema(func(in *ChangeCustomerInput) []form.Component {
			return []form.Component{
				form.NewSelect(&in.CustomerID).
					Relationship(&in.Customer, &in.Customer.Name).
					Label("Customer").
					Searchable().
					Required(),
			}
		}).
		FillFunc(func(_ context.Context, order *models.Order) (ChangeCustomerInput, error) {
			return ChangeCustomerInput{CustomerID: order.CustomerID}, nil
		}).
		ModalHeadingFunc(func(_ context.Context, order *models.Order) string {
			return "Move order #" + order.Number
		}).
		ModalDescriptionFunc(func(_ context.Context, order *models.Order) string {
			return "Its total of $" + order.Total.String() + " moves with it."
		}).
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

//#endregion actions/modals/2
