package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

//#region actions/modals/confirmation-5

// Restock receives a carton of ten units.
type Restock struct{}

// Definition explains why a product cannot receive stock.
func (Restock) Definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.Label("Receive ten units").Icon(schema.IconPackagePlus).AuthorizationTooltip().
		DisabledFunc(func(p *models.Product) bool { return p.Status == models.ProductStatusArchived }).
		TooltipFunc(func(_ context.Context, p *models.Product) string {
			if p.Status != models.ProductStatusArchived {
				return ""
			}

			return "An archived product takes no stock."
		})
}

// Authorize returns the catalog policy's denial to the trigger.
func (Restock) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

//#endregion actions/modals/confirmation-5

// Handle adds the carton to the stock count.
func (Restock) Handle(ctx context.Context, p *models.Product, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, p, db.Values{"stock": p.Stock + 10}); err != nil {
		return nil, err
	}
	return action.Success("Stock received."), nil
}
