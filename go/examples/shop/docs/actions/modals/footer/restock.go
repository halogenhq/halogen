// Package admin holds the restock with a footer action of the Go edition's
// page "Ask for input in a modal" (docs/go/actions/modals.md).
package admin

//#region actions/modals/6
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

// RestockInput is how many units arrived.
type RestockInput struct {
	Quantity int `json:"quantity"`
}

// Restock adds the units that arrived to a product's stock.
type Restock struct{}

// Definition asks for the units received.
func (Restock) Definition(d *action.Definition[models.Product, RestockInput]) *action.Definition[models.Product, RestockInput] {
	return d.Icon(schema.IconPackagePlus).
		Schema(func(in *RestockInput) []form.Component {
			return []form.Component{
				form.NewTextInput(&in.Quantity).
					Label("Units received").
					Required().
					MinValue(1).
					MaxValue(10_000).
					Suffix("units"),
			}
		}).
		ModalSubmitActionLabel("Add to stock")
}

// Authorize lets the team members who change the catalog restock it.
func (Restock) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle adds the units to the stock.
func (Restock) Handle(ctx context.Context, p *models.Product, _ *models.User, input RestockInput) (*action.Result, error) {
	if err := model.Update(ctx, p, db.Values{"stock": p.Stock + input.Quantity}); err != nil {
		return nil, err
	}

	return action.Success("Stock added."), nil
}

// RestockAndActivateInput is the units that RestockAndActivate adds.
type RestockAndActivateInput struct {
	Quantity int `json:"quantity"`
}

// RestockAndActivate adds the units and puts the product on sale.
type RestockAndActivate struct{}

// Definition asks for the units again, filled from Restock's modal.
func (RestockAndActivate) Definition(d *action.Definition[models.Product, RestockAndActivateInput]) *action.Definition[models.Product, RestockAndActivateInput] {
	return d.Icon(schema.IconCircleCheck).
		Schema(func(in *RestockAndActivateInput) []form.Component {
			return []form.Component{form.NewTextInput(&in.Quantity).Required().MinValue(1)}
		}).
		ModalDescription("The product goes on sale with these units.")
}

// Authorize lets the team members who change the catalog activate it.
func (RestockAndActivate) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle adds the units and activates the product in one write.
func (RestockAndActivate) Handle(ctx context.Context, p *models.Product, _ *models.User, input RestockAndActivateInput) (*action.Result, error) {
	if err := model.Update(ctx, p, db.Values{
		"stock":  p.Stock + input.Quantity,
		"status": models.ProductStatusActive,
	}); err != nil {
		return nil, err
	}

	return action.Success(p.Name + " is on sale."), nil
}

// Fill starts from the units in Restock's modal.
func (RestockAndActivate) Fill(_ *models.Product, _ *models.User, restock RestockInput) RestockAndActivateInput {
	return RestockAndActivateInput{Quantity: restock.Quantity}
}

// RestockOrActivate is Restock, with Restock and activate beside its submit
// button.
func RestockOrActivate() *action.RecordAction[models.Product, models.User, RestockInput] {
	return action.NewRecordAction(Restock{}).ExtraFooterAction(RestockAndActivate{})
}

//#endregion actions/modals/6
