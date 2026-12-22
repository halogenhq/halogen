// Package billing holds the samples for docs/users/tenant-domains-and-billing.md.
package billing

import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"shop/docs/users-and-access/tenant-pages/billing/models"
)

//#region users-and-access/tenant-pages/billing-1

// Subscriptions is the stores' billing: their subscriptions, and the payment
// service's portal.
type Subscriptions struct{}

func (Subscriptions) Billing(_ *web.Request, store *models.Store) *web.Response {
	return web.Redirect("https://billing.example.com/portal/" + store.Slug)
}

func (Subscriptions) IsSubscribed(ctx context.Context, store *models.Store) (bool, error) {
	return model.Query[models.Subscription]().
		WhereEq("store_id", store.ID).
		Where("ends_at", ">", time.Now()).
		Exists(ctx)
}

//#endregion users-and-access/tenant-pages/billing-1
