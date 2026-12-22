// Package admin holds the trigger samples for docs/actions/index.md.
package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	queued "shop/docs/actions/queued-actions/ratelimits"
	results "shop/docs/actions/results/admin"
	"shop/models"
)

type (
	// MarkAsShipped is Shop's own action.
	MarkAsShipped = shop.MarkAsShipped
	// ResendConfirmation is the queued actions page's.
	ResendConfirmation = queued.ResendConfirmation
	// DownloadPackingSlip is the results page's.
	DownloadPackingSlip = results.DownloadPackingSlip
)

// orders is Shop's own orders resource, as a reader's admin package holds it.
func orders() *halogen.Resource[models.Order, models.User] {
	return shop.Orders()
}

// OpenCustomer opens the order's customer.
func OpenCustomer() *action.URLAction[models.Order] {
	return action.NewURLAction[models.Order]("Open customer").
		Icon(schema.IconUser).
		URLFunc(func(ctx context.Context, order *models.Order) (string, error) {
			return shop.Customers().EditURL(ctx, &models.Customer{ID: order.CustomerID})
		})
}
