// Package admin holds the action samples for docs/actions/bulk-actions.md.
package admin

//#region actions/bulk-actions/3
import (
	"context"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// PutOnSale applies one discount to the whole selection.
type PutOnSale struct{}

// Discount is the percentage off the regular price.
type Discount struct {
	Percent int64 `json:"percent"`
}

// Definition collects the discount before starting the transaction.
func (PutOnSale) Definition(d *action.Definition[models.Product, Discount]) *action.Definition[models.Product, Discount] {
	return d.Icon(schema.IconPercent).
		Schema(func(in *Discount) []form.Component {
			return []form.Component{
				form.NewTextInput(&in.Percent).Label("Discount").Required().MinValue(5).MaxValue(70).Suffix("%"),
			}
		}).
		Atomic().
		FailureNotificationTitle("The sale didn't start")
}

// Authorize checks the catalog policy for each product.
func (PutOnSale) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle stops the sale if a selected product is off the shelf.
func (PutOnSale) Handle(ctx context.Context, p *models.Product, _ *models.User, in Discount) error {
	if p.Status != models.ProductStatusActive {
		return action.Fail(fmt.Sprintf("%s isn't in the store", p.Name))
	}
	price := p.Price.Mul(numeric.New(100-in.Percent, 2)).Round(2)
	return model.Update(ctx, p, db.Values{"sale_price": price})
}

//#endregion actions/bulk-actions/3
