// Package admin holds the queued bulk action of the Go edition's page "Run
// long actions in the background" (docs/go/actions/queued-actions.md).
package admin

//#region actions/queued-actions/1
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ArchiveSelected takes the selected products off the store, a chunk of them
// at a time on the queue.
type ArchiveSelected struct{}

// Definition asks the user to confirm, offers the action on the products
// still on sale or in draft, and runs it on the queue.
func (ArchiveSelected) Definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.Label("Archive").
		Icon(schema.IconArchive).
		RequiresConfirmation().
		VisibleFunc(func(product *models.Product) bool { return product.Status != models.ProductStatusArchived }).
		Queued()
}

// Authorize lets the user archive a product they may change.
func (ArchiveSelected) Authorize(ctx context.Context, user *models.User, product *models.Product) error {
	return policies.UpdateProduct(product)(ctx, user)
}

// Handle archives product, one of the selected products.
func (ArchiveSelected) Handle(ctx context.Context, product *models.Product, _ *models.User, _ struct{}) error {
	return model.Update(ctx, product, db.Values{"status": models.ProductStatusArchived})
}

//#endregion actions/queued-actions/1
