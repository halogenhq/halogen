package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

func createCategoriesTable(ctx context.Context) error {
	return schema.Create(ctx, "categories", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("publication_id").Constrained().CascadeOnDelete()
		table.ForeignID("parent_id").Nullable().References("categories").NullOnDelete()
		table.String("name")
		table.String("slug")
		table.String("color").Length(7).Nullable()
		// The section's place in the website's menu, from 1.
		table.Integer("position").Default(0)
		table.Timestamps()

		// Each title files its posts under sections of its own, found by
		// their slugs.
		table.Unique("publication_id", "slug")
		// A section's subsections, and a title's sections in the order of
		// the menu, which the Categories list keeps.
		table.Index("parent_id")
		table.Index("publication_id", "name")
		table.Index("publication_id", "position")
	})
}

func createCategoryUserTable(ctx context.Context) error {
	return schema.Create(ctx, "category_user", func(table *schema.Blueprint) {
		table.ForeignID("category_id").Constrained().CascadeOnDelete()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()

		table.Unique("category_id", "user_id")
		// A staff member's beats.
		table.Index("user_id")
	})
}

func createTagsTable(ctx context.Context) error {
	return schema.Create(ctx, "tags", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("publication_id").Constrained().CascadeOnDelete()
		table.String("name")
		table.String("handle")
		table.Timestamps()

		// Each title curates its own tags.
		table.Unique("publication_id", "name")
		table.Unique("publication_id", "handle")
	})
}

func createPostsTable(ctx context.Context) error {
	return schema.Create(ctx, "posts", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("publication_id").Constrained().CascadeOnDelete()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.ForeignID("reviewer_id").Nullable().References("users").NullOnDelete()
		table.ForeignID("category_id").Nullable().References("categories").NullOnDelete()
		table.ForeignID("subcategory_id").Nullable().References("categories").NullOnDelete()
		table.String("title")
		table.String("slug")
		table.String("seo_title").Nullable()
		table.Text("excerpt").Nullable()
		table.LongText("content").Nullable()
		table.String("cover").Nullable()
		table.Boolean("cover_licensed").Default(false)
		table.String("stage").Default("draft")
		table.Boolean("published").Default(false)
		table.Timestamp("published_at").Nullable()
		table.Date("expires_on").Nullable()
		table.String("visibility").Default("public")
		table.Boolean("comments_enabled").Default(true)
		table.Boolean("featured").Default(false)
		table.Integer("reading_time").Nullable()
		table.BigInteger("fee").Nullable()
		table.String("canonical_url").Nullable()
		table.BigInteger("lock_version").Default(0)
		table.Timestamps()

		// A title's posts, which every list of the panel starts from, in the
		// order of each of the posts' and the drafts' sorts, and by the Stage
		// filter.
		table.Index("publication_id", "created_at")
		table.Index("publication_id", "id")
		table.Index("publication_id", "title")
		table.Index("publication_id", "stage")
		table.Index("publication_id", "published_at")
		table.Index("publication_id", "updated_at")
		// A writer's posts and drafts.
		table.Index("user_id", "published")
		// The other keys: a reviewer's posts, and a section's and a
		// subsection's, which the Category filter and the posts' counts read.
		table.Index("reviewer_id")
		table.Index("category_id")
		table.Index("subcategory_id")
		// The slug that a save checks, and the Cover filter.
		table.Index("slug")
		table.Index("cover")
		// What is out, and when: the Published filter, the Calendar and the
		// weekly chart.
		table.Index("published_at")
		table.Index("published", "published_at")
	})
}

func createPostTagTable(ctx context.Context) error {
	return schema.Create(ctx, "post_tag", func(table *schema.Blueprint) {
		table.ForeignID("post_id").Constrained().CascadeOnDelete()
		table.ForeignID("tag_id").Constrained().CascadeOnDelete()

		table.Unique("post_id", "tag_id")
		// A tag's posts, which the Tags list counts.
		table.Index("tag_id")
	})
}

func createCommentsTable(ctx context.Context) error {
	return schema.Create(ctx, "comments", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("post_id").Constrained().CascadeOnDelete()
		table.String("author_name")
		table.String("author_email")
		table.Text("body")
		table.String("status").Default("pending")
		table.String("ip_address").Length(45).Nullable()
		table.Timestamps()
		table.SoftDeletes()

		// A post's comments, which the posts list counts and a post's delete
		// removes.
		table.Index("post_id")
		// The queue's tabs by their default sort, and the Received filter and
		// sort across them.
		table.Index("status", "created_at")
		table.Index("created_at")
		// The trash, which the Deleted records filter lists.
		table.Index("deleted_at")
	})
}

func createRedirectsTable(ctx context.Context) error {
	// A path tells case and accents apart, which MySQL's and MariaDB's
	// default collations ignore.
	dialect := db.From(ctx).Dialect()
	exact := dialect == db.MySQL || dialect == db.MariaDB

	return schema.Create(ctx, "redirects", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("post_id").Nullable().Constrained().CascadeOnDelete()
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
