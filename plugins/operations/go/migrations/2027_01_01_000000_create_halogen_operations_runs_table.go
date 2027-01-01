package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createRunsTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_operations_runs", func(table *schema.Blueprint) {
		table.ID()
		// A job's ID, or the ID of a panel's queued run.
		table.String("run_id").Unique()
		table.String("kind")
		table.String("name")
		table.String("label")
		table.String("connection").Nullable()
		table.String("queue").Nullable()
		table.Integer("attempts").Nullable()
		table.String("outcome")
		table.BigInteger("duration_ms").Nullable()
		table.Timestamp("started_at").Nullable()
		table.Timestamp("finished_at").Nullable()
		table.String("panel").Nullable()
		table.String("tenant").Nullable()
		table.String("user_id").Nullable()
		table.Index("finished_at")
		table.Index("kind", "name", "id")
	})
}
