// Package migrations creates the coupons and the suppliers of the Go
// edition's page "Assign tenant ownership to records"
// (docs/go/tenancy/ownership.md).
package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All creates the coupons, the suppliers and the join table of the
// suppliers' stores.
var All = []db.Migration{
	{Name: "2026_12_13_091000_create_coupons_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "coupons", func(table *schema.Blueprint) {
			table.ID()
			table.ForeignID("store_id").Constrained().CascadeOnDelete()
			table.String("code")
			table.Integer("percent_off")
			table.Timestamps()
			table.Unique("store_id", "code")
		})
	}},
	{Name: "2026_12_13_091001_create_suppliers_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "suppliers", func(table *schema.Blueprint) {
			table.ID()
			table.String("name")
			table.String("email")
			table.Timestamps()
		})
	}},
	{Name: "2026_12_13_091002_create_store_supplier_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "store_supplier", func(table *schema.Blueprint) {
			table.ForeignID("store_id").Constrained().CascadeOnDelete()
			table.ForeignID("supplier_id").Constrained().CascadeOnDelete()
			table.Unique("store_id", "supplier_id")
		})
	}},
}
