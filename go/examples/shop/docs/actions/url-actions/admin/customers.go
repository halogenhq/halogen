// Package admin holds the links of the Go edition's page "Link out with an
// action" (docs/go/actions/url-actions.md).
package admin

//#region actions/url-actions/1
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Email writes to the customer.
func Email() *action.URLAction[models.Customer] {
	return action.NewURLAction[models.Customer]("Email").
		Icon(schema.IconMail).
		URLFunc(func(_ context.Context, customer *models.Customer) (string, error) {
			return "mailto:" + customer.Email, nil
		})
}

// NewOrder starts an order for the customer in orders, the panel's orders
// resource, shipping to the customer's country.
func NewOrder(orders *halogen.Resource[models.Order, models.User]) *action.URLAction[models.Customer] {
	return action.NewURLAction[models.Customer]("New order").
		Icon(schema.IconShoppingCart).
		URLFunc(func(ctx context.Context, customer *models.Customer) (string, error) {
			return orders.CreateURL(ctx, func(data *form.FormData[models.Order]) {
				data.Set(&data.Record().CustomerID, customer.ID)
				data.Set(&data.Record().ShippingCountry, customer.Country)
			})
		})
}

// Customers offers each customer's email beside the menu that starts their
// next order, edits or deletes them.
func Customers(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.Customer, models.User] {
	return customers().RecordActions(
		Email(),
		action.NewActionGroup(NewOrder(orders), action.NewEditAction(), action.NewDeleteAction()),
	)
}

//#endregion actions/url-actions/1
