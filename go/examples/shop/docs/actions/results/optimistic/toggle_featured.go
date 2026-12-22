package admin

//#region actions/results/optimistic-3
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ToggleFeatured puts a product on the home page, or takes it off, and
// shows its new flag in its row at once.
type ToggleFeatured struct{}

func (ToggleFeatured) Definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.Icon(schema.IconStar).OptimisticFunc(func(product *models.Product) *action.RowPatch {
		return action.NewRowPatch().Set(&product.Featured, !product.Featured)
	})
}

func (ToggleFeatured) Authorize(ctx context.Context, user *models.User, product *models.Product) error {
	return policies.UpdateProduct(product)(ctx, user)
}

func (ToggleFeatured) Handle(ctx context.Context, product *models.Product, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, product, db.Values{"featured": !product.Featured}); err != nil {
		return nil, err
	}

	return action.None(), nil
}

//#endregion actions/results/optimistic-3
