// Package migrations creates the Redirects plugin's table, which the plugin
// adds to the application's migrations, so that migrate runs it with the
// application's own, in the order of their names.
package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All are the plugin's migrations, in order.
var All = []db.Migration{
	{Name: "0001_01_01_000017_create_redirects_table", Run: createRedirectsTable},
}

func createRedirectsTable(ctx context.Context) error {
	// A path tells case and accents apart, which MySQL's and MariaDB's
	// default collations ignore.
	dialect := db.From(ctx).Dialect()
	exact := dialect == db.MySQL || dialect == db.MariaDB

	return schema.Create(ctx, "redirects", func(table *schema.Blueprint) {
		table.ID()
		// The key of a post of the application, whose table the plugin
		// doesn't know: the application's own migration constrains it, so
		// that the database removes a deleted post's kept links.
		table.ForeignID("post_id").Nullable()
		// A post's path is its slug, of up to 255 characters, after the
		// deploy's prefix.
		from := table.String("from_path").Length(512).Unique()
		to := table.String("to_path").Length(512).Index()
		if exact {
			from.Collation("utf8mb4_bin")
			to.Collation("utf8mb4_bin")
		}
		table.String("status").Default("moved_permanently")
		table.Timestamps()

		// A post's old links, and the list's default sort.
		table.Index("post_id")
		table.Index("created_at")
	})
}
