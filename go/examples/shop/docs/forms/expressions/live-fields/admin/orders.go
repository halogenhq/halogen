// Package admin holds the samples of the page "React to input on the server"
// (docs/forms/conditional-fields.md).
package admin

//#region forms/expressions/live-fields-1
import (
	"context"
	"errors"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders fills an order's shipping country from its customer.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20),
				form.NewSelect(&o.CustomerID).
					Relationship(&o.Customer, &o.Customer.Name).
					Label("Customer").
					Searchable().
					Required().
					AfterStateUpdated(func(ctx context.Context, state *form.State) error {
						return fillShippingCountry(ctx, state, o)
					}),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// fillShippingCountry ships an order to where its customer lives, which the
// team can change for a gift.
func fillShippingCountry(ctx context.Context, state *form.State, o *models.Order) error {
	id, ok := state.Get(&o.CustomerID)
	if !ok {
		return nil
	}
	customer, err := model.Find[models.Customer](ctx, id)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return nil
	}
	if err != nil {
		return err
	}
	state.Set(&o.ShippingCountry, customer.Country)

	return nil
}

//#endregion forms/expressions/live-fields-1

var panels = halogen.For[models.User]()
