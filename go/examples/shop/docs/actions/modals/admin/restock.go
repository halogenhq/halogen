// Package admin holds the actions of the Go edition's page "Ask for input in
// a modal" (docs/go/actions/modals.md).
package admin

//#region actions/modals/1
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// RestockInput is how many units arrived from the supplier.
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
		ModalDescription("The units go on sale as soon as you add them.").
		ModalSubmitActionLabel("Add to stock").
		ModalWidth(schema.WidthMD)
}

// Authorize lets the team members who change the catalog restock it.
func (Restock) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle adds the units to the stock.
func (Restock) Handle(ctx context.Context, p *models.Product, _ *models.User, input RestockInput) (*action.Result, error) {
	stock := p.Stock + input.Quantity
	if err := model.Update(ctx, p, db.Values{"stock": stock}); err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("%s now has %d units.", p.Name, stock)), nil
}

//#endregion actions/modals/1
