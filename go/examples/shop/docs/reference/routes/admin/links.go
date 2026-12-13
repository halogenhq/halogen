// Package admin holds a link to an order's edit page, of the Go edition's
// page "Route registration and typed URLs" (docs/go/reference/routes.md).
package admin

//#region reference/routes/2
import (
	"context"

	"shop/models"
)

// editOrder returns the URL of order's edit page in the request's panel,
// under its tenant.
func editOrder(ctx context.Context, order *models.Order) (string, error) {
	return Orders().EditURL(ctx, order)
}

//#endregion reference/routes/2
