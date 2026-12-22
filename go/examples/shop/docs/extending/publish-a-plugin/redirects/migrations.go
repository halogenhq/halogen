// Package migrations contains the examples for docs/extending/publish-a-plugin.md.
package migrations

//#region extending/publish-a-plugin/10
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All are the application's migrations, in order.
var All = []db.Migration{
	{Name: "2026_12_12_090000_constrain_redirects_to_posts", Run: constrainRedirectsToPosts},
}

func constrainRedirectsToPosts(ctx context.Context) error {
	return schema.Alter(ctx, "redirects", func(table *schema.Blueprint) {
		table.Foreign("post_id").References("posts", "id").CascadeOnDelete()
	})
}

//#endregion extending/publish-a-plugin/10
