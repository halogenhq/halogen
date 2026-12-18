package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

func createExampleTable(ctx context.Context) error {
	// MySQL's and MariaDB's default collations ignore case and accents, which
	// a name that tells them apart can't.
	dialect := db.From(ctx).Dialect()

	return schema.Create(ctx, "example", func(table *schema.Blueprint) {
		table.ID()
		name := table.String("name").Unique()
		if dialect == db.MySQL || dialect == db.MariaDB {
			name.Collation("utf8mb4_bin")
		}
		table.Timestamps()
	})
}
