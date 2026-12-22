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

func orderLinks(ctx context.Context, order *models.Order) ([]string, error) {
	orders := Orders()
	list, err := orders.IndexURL(ctx)
	if err != nil {
		return nil, err
	}
	create, err := orders.CreateURL(ctx)
	if err != nil {
		return nil, err
	}
	view, err := orders.ViewURL(ctx, order)
	if err != nil {
		return nil, err
	}
	return []string{list, create, view}, nil
}

//#endregion resources/labels-and-urls/routes-2
