package admin

import (
	"context"
	"time"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// BackUpOrders writes every order to the archive.
type BackUpOrders struct{}

//#region actions/queued-actions/queue

// Definition gives the backup a queue of its own and six hours to finish.
func (BackUpOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Icon(schema.IconArchive).
		Queue("backups").
		Timeout(6 * time.Hour).
		WithoutOverlapping()
}

//#endregion actions/queued-actions/queue

// Authorize lets the users who list the orders back them up.
func (BackUpOrders) Authorize(ctx context.Context, user *models.User) error {
	return policies.ViewAnyOrders()(ctx, user)
}

// Handle writes the archive.
func (BackUpOrders) Handle(context.Context, *models.User, struct{}) (*action.Result, error) {
	return action.Success("The orders are backed up."), nil
}
