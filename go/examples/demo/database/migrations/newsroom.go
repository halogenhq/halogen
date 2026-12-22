package migrations

import (
	"context"
	"slices"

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
		table.String("icon").Nullable()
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
		table.Boolean("lead_editor").Default(false)
		table.Date("since").Nullable()

		table.Unique("category_id", "user_id")
		// A staff member's beats.
		table.Index("user_id")
	})
}

func createPostTagsTable(ctx context.Context) error {
	return schema.Create(ctx, "post_tags", func(table *schema.Blueprint) {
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
	err := schema.Create(ctx, "posts", func(table *schema.Blueprint) {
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
		table.Timestamp("submitted_at").Nullable()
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
		// order of each of the posts' and the drafts' sorts. The key's comes
		// first: MySQL reads all of a title's posts through the first of these,
		// which then follows the table's own order.
		table.Index("publication_id", "id")
		table.Index("publication_id", "created_at")
		table.Index("publication_id", "title")
		table.Index("publication_id", "published_at")
		table.Index("publication_id", "submitted_at")
		table.Index("publication_id", "updated_at")
		// The Author column's sort reads a title's posts with their writers'
		// keys from the index alone. The key comes last, since only InnoDB and
		// SQLite add it themselves.
		table.Index("publication_id", "user_id", "id")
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
	})
	if err != nil {
		return err
	}

	// The order that the posts list opens in, of the published posts and of
	// every post: by stage, the latest first and the posts without a date last,
	// where only PostgreSQL needs telling. When a filter keeps half of the
	// posts, MySQL and MariaDB cost two indexes of the same columns alike and
	// take the first.
	publishedAt := "published_at DESC"
	if db.From(ctx).Dialect() == db.Postgres {
		publishedAt += " NULLS LAST"
	}

	return exec(ctx,
		"CREATE INDEX posts_publication_id_published_stage_published_at_id_index "+
			"ON posts (publication_id, published, stage, "+publishedAt+", id DESC)",
		"CREATE INDEX posts_publication_id_stage_published_at_id_published_index "+
			"ON posts (publication_id, stage, "+publishedAt+", id DESC, published)",
	)
}

func createPostTagTable(ctx context.Context) error {
	return schema.Create(ctx, "post_tag", func(table *schema.Blueprint) {
		table.ForeignID("post_id").Constrained().CascadeOnDelete()
		table.ForeignID("tag_id").References("post_tags").CascadeOnDelete()

		table.Unique("post_id", "tag_id")
		// A tag's posts, which the Tags list counts.
		table.Index("tag_id")
	})
}

func createCommentsTable(ctx context.Context) error {
	isPostgres := db.From(ctx).Dialect() == db.Postgres
	err := schema.Create(ctx, "comments", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("post_id").Constrained().CascadeOnDelete()
		table.String("author_name")
		table.String("author_email")
		table.Text("body")
		// MySQL costs an index by the lengths that its columns declare.
		table.String("status").Length(20).Default("pending")
		table.String("ip_address").Length(45).Nullable()
		table.BigInteger("lock_version").Default(0)
		table.Timestamps()
		table.SoftDeletes()

		// A post's comments, which the posts list counts and a post's delete
		// removes.
		table.Index("post_id")
		// The queue's tabs by their default sort, with the post that each
		// count asks for its title.
		if !isPostgres {
			table.Index("status", "deleted_at", "created_at", "id", "post_id")
		}
		// The Received filter and sort across the tabs.
		table.Index("created_at")
		// The trash, which the Deleted records filter lists.
		table.Index("deleted_at")
	})
	if err != nil || !isPostgres {
		return err
	}

	// PostgreSQL reads the queue in order from an index of the comments
	// outside the trash alone.
	return exec(ctx, "CREATE INDEX comments_status_created_at_id_index "+
		"ON comments (status, created_at, id) INCLUDE (post_id) WHERE deleted_at IS NULL")
}

// The plugin's own table can't name the posts, so the host's foreign key removes a deleted post's kept links.
func constrainRedirectsToPosts(ctx context.Context) error {
	keys, err := schema.ForeignKeys(ctx, "redirects")
	if err != nil {
		return err
	}
	// A database that created the table before the plugin took it over, under
	// the migration's name that the plugin keeps, has the key already.
	for _, key := range keys {
		if key.ForeignTable == "posts" && slices.Equal(key.Columns, []string{"post_id"}) {
			return nil
		}
	}

	return schema.Alter(ctx, "redirects", func(table *schema.Blueprint) {
		table.Foreign("post_id").References("posts", "id").CascadeOnDelete()
	})
}
