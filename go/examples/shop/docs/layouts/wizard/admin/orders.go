// Package admin holds the samples of the Go edition's page "Wizard"
// (docs/go/layouts/wizard.md) that a panel's package holds.
package admin

//#region layouts/wizard/3
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose form takes an order in three steps.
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
			return form.New(form.NewWizard().
				SkippableOn(schema.OperationEdit).
				SubmitLabel("Place order").
				Step(form.NewStep("Customer").
					Description("Who the order is for.").
					Icon(schema.IconUser).
					Schema(form.NewSelect(&o.CustomerID).
						Relationship(&o.Customer, "name").
						Searchable().
						Required()).
					AfterValidation(shipToCustomer(o))).
				Step(form.NewStep("Shipping").
					Icon(schema.IconTruck).
					Schema(form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100))).
				Step(form.NewStep("Review").
					Icon(schema.IconReceipt).
					Columns(2).
					Schema(
						form.NewTextInput(&o.Number).Prefix("#").Required().Unique(),
						form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
						form.NewDateTimePicker(&o.PlacedAt).Required(),
						form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
					)))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// shipToCustomer suggests the customer's own country as the one the order
// ships to.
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

//#endregion layouts/wizard/3

var panels = halogen.For[models.User]()
