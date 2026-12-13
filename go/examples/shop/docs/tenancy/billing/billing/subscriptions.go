// Package billing holds the stores' billing of the Go edition's page
// "Require a tenant subscription" (docs/go/tenancy/billing.md).
package billing

import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/web"

	"shop/docs/tenancy/billing/models"
)

//#region tenancy/billing/1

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

//#endregion tenancy/billing/1
