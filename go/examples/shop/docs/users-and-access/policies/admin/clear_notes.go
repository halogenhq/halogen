package admin

//#region users-and-access/policies/reuse
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// ClearNotes empties an order's notes.
type ClearNotes struct{}

// Definition keeps the action's defaults.
func (ClearNotes) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d
}

// Authorize asks what the order's Edit page asks.
func (ClearNotes) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle empties the notes.
func (ClearNotes) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"notes": nil}); err != nil {
		return nil, err
	}

	return action.Success("The notes are gone."), nil
}

//#endregion users-and-access/policies/reuse
