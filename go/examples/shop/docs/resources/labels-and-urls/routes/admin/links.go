// Package admin holds a link to an order's edit page, of the page "Labels and
// URLs" (docs/resources/labels-and-urls.md).
package admin

//#region resources/labels-and-urls/routes-2
import (
	"context"

	"shop/models"
)

// editOrder returns the URL of order's edit page in the request's panel,
// under its tenant.
func editOrder(ctx context.Context, order *models.Order) (string, error) {
	return Orders().EditURL(ctx, order)
}

//#endregion resources/labels-and-urls/routes-2
