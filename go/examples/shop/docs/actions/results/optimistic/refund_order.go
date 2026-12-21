package admin

//#region actions/results/optimistic-4
import (
	"context"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// RefundOrder gives the customer their money back, on the order as the user
// reviewed it.
type RefundOrder struct{}

func (RefundOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Refund").
		Icon(schema.IconUndo2).
		Color(schema.ColorDanger).
		RequiresConfirmation().
		RequiresVersion()
}

//#endregion actions/results/optimistic-4

func (RefundOrder) Authorize(context.Context, *models.User, *models.Order) error {
	return nil
}

func (RefundOrder) Handle(context.Context, *models.Order, *models.User, struct{}) (*action.Result, error) {
	return action.None(), nil
}
