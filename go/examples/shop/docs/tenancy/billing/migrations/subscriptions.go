// Package migrations creates the stores' subscriptions of the Go edition's
// page "Require a tenant subscription" (docs/go/tenancy/billing.md).
package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All creates the subscriptions table.
var All = []db.Migration{{Name: "2026_12_13_090000_create_subscriptions_table", Run: func(ctx context.Context) error {
	return schema.Create(ctx, "subscriptions", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("store_id").Constrained().CascadeOnDelete()
		table.Timestamp("ends_at")
		table.Timestamps()
	})
}}}
