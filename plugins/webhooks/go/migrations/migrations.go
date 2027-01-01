// Package migrations creates the plugin's tables, which the plugin adds to
// the application's migrations.
package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All are the plugin's migrations, in order.
var All = []db.Migration{
	{Name: "2027_01_01_000000_create_webhook_tables", Run: createTables},
}

func createTables(ctx context.Context) error {
	if err := schema.Create(ctx, "halogen_webhook_endpoints", func(b *schema.Blueprint) {
		b.ID()
		b.String("tenant").Nullable()
		b.String("name")
		b.Text("url")
		b.JSON("events")
		b.Text("secret")
		b.Boolean("is_active").Default(true)
		b.BigInteger("failures").Default(0)
		b.Timestamp("failing_since").Nullable()
		b.Timestamp("disabled_at").Nullable()
		b.Timestamps()
		b.Index("tenant")
	}); err != nil {
		return err
	}
	if err := schema.Create(ctx, "halogen_webhook_deliveries", func(b *schema.Blueprint) {
		b.UUID("id").Primary()
		b.ForeignID("endpoint_id").References("halogen_webhook_endpoints").CascadeOnDelete()
		b.String("event")
		// The body as it is signed and sent, whose keys a JSON column would put in an order of its own.
		b.LongText("payload")
		b.String("status")
		b.BigInteger("attempts").Default(0)
		b.Integer("response_status").Nullable()
		b.Timestamp("created_at")
		b.Timestamp("finished_at").Nullable()
		b.Index("endpoint_id", "created_at")
		b.Index("status", "created_at")
		b.Index("created_at")
	}); err != nil {
		return err
	}

	return schema.Create(ctx, "halogen_webhook_attempts", func(b *schema.Blueprint) {
		b.ID()
		b.ForeignUUID("delivery_id").References("halogen_webhook_deliveries").CascadeOnDelete()
		b.BigInteger("number")
		b.Integer("response_status").Nullable()
		b.Text("response_body").Nullable()
		b.Text("error").Nullable()
		b.BigInteger("duration_ms")
		b.Timestamp("created_at")
		b.Index("delivery_id", "number")
	})
}
