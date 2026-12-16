// Package models holds the stores' subscriptions of the Go edition's page
// "Require a tenant subscription" (docs/go/tenancy/billing.md).
package models

import (
	"time"

	"go.laravel.com/model"

	shop "shop/models"
)

// Subscription is a store's subscription to the shop's software, which the
// payment service's webhooks keep.
type Subscription struct {
	model.Model

	ID        int64     `json:"id"`
	StoreID   int64     `json:"store_id"`
	EndsAt    time.Time `json:"ends_at"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

// Store is Shop's own, as a reader's models package holds it beside the
// subscriptions.
type Store = shop.Store
