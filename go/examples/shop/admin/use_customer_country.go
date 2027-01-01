package admin

//#region forms/field-basics/form-actions-1
import (
	"context"
	"net/http"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// UseCustomerCountry fills an order's shipping country from its customer's,
// where their orders ship unless they ask for another. The form shows the
// country at once, and the save writes it.
type UseCustomerCountry struct{}

// Definition shows the action as an icon beside the field.
func (UseCustomerCountry) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Use the customer's country").
		Icon(schema.IconMapPin).
		IconButton()
}

// Authorize lets those who may change the order, or take one on the create
// page, run it.
func (UseCustomerCountry) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	if order == nil {
		return policies.CreateOrder()(ctx, user)
	}

	return policies.UpdateOrder(order)(ctx, user)
}

// Handle sets the shipping country to the chosen customer's.
func (UseCustomerCountry) Handle(ctx context.Context, state *form.State, o *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	noCustomer := web.Errorf(http.StatusUnprocessableEntity, "Choose the customer first.")
	id, chosen := state.Get(&o.CustomerID)
	if !chosen {
		return nil, noCustomer
	}
	customer, err := model.Find[models.Customer](ctx, id)
	if db.IsNotFound(err) {
		return nil, noCustomer
	}
	if err != nil {
		return nil, err
	}
	state.Set(&o.ShippingCountry, customer.Country)

	return action.None(), nil
}

//#endregion forms/field-basics/form-actions-1
