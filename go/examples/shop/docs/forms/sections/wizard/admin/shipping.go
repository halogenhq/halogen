package admin

//#region forms/sections/wizard-3
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ShippingForm asks for the customer, then suggests their country as the
// one the order ships to.
func ShippingForm(o *models.Order) *form.Form {
	return form.New(form.NewWizard().
		Step(form.NewStep("Customer").
			Schema(form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Label("Customer").Required()).
			AfterValidation(shipToCustomer(o))).
		Step(form.NewStep("Shipping").
			Schema(form.NewTextInput(&o.ShippingCountry).Required())))
}

func shipToCustomer(o *models.Order) func(context.Context, *form.State) error {
	return func(ctx context.Context, state *form.State) error {
		id, ok := state.Get(&o.CustomerID)
		if !ok {
			return nil
		}
		customer, err := model.Find[models.Customer](ctx, id)
		if db.IsNotFound(err) {
			return nil
		}
		if err != nil {
			return err
		}
		state.Set(&o.ShippingCountry, customer.Country)

		return nil
	}
}

//#endregion forms/sections/wizard-3
