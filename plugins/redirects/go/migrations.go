package redirects

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

var migrations = []db.Migration{
	{Name: "2027_01_01_000000_create_halogen_redirects_table", Run: createRedirectsTable},
	{Name: "2027_01_01_000001_create_halogen_missing_pages_table", Run: createMissingPagesTable},
}

func createRedirectsTable(ctx context.Context) error {
	exact := ignoresCase(ctx)

	return schema.Create(ctx, "halogen_redirects", func(table *schema.Blueprint) {
		table.ID()
		table.String("owner_type").Nullable()
		table.String("owner_id").Nullable()
		from := table.String("from_path").Length(longest).Unique()
		to := table.Text("to_path")
		if exact {
			from.Collation("utf8mb4_bin")
			to.Collation("utf8mb4_bin")
		}
		table.String("status").Default(string(StatusPermanent))
		table.BigInteger("hits").Default(0)
		table.Timestamp("last_hit_at").Nullable()
		table.Timestamps()

		// A record's old addresses, and the list's default sort.
		table.Index("owner_type", "owner_id")
		table.Index("created_at")
	})
}

func createMissingPagesTable(ctx context.Context) error {
	exact := ignoresCase(ctx)

	return schema.Create(ctx, "halogen_missing_pages", func(table *schema.Blueprint) {
		table.ID()
		path := table.String("path").Length(longest).Unique()
		if exact {
			path.Collation("utf8mb4_bin")
		}
		table.BigInteger("hits").Default(1)
		table.String("linked_from").Length(longest).Nullable()
		table.Boolean("has_own_link").Default(false)
		table.Timestamp("first_seen_at")
		table.Timestamp("last_seen_at").Index()
		table.Timestamp("ignored_at").Nullable()
	})
}

// A path tells case and accents apart, which MySQL's and MariaDB's default
// collations ignore.
func ignoresCase(ctx context.Context) bool {
	dialect := db.From(ctx).Dialect()

	return dialect == db.MySQL || dialect == db.MariaDB
}
