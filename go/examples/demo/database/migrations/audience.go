package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

func createSubscribersTable(ctx context.Context) error {
	err := schema.Create(ctx, "subscribers", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("publication_id").Constrained().CascadeOnDelete()
		table.String("email")
		table.String("first_name")
		table.String("last_name").Nullable()
		table.String("status").Default("pending")
		table.JSON("interests").Default("[]")
		table.String("locale").Length(5).Default("en")
		table.String("source").Default("website")
		table.Timestamp("confirmed_at").Nullable()
		table.Timestamps()

		// A reader subscribes to each title's newsletter apart.
		table.Unique("publication_id", "email")
		// A title's readers of one status in the order that the list opens in,
		// and by the day on which they subscribed, then by the list's other sorts
		// and filters.
		table.Index("publication_id", "status", "id")
		table.Index("publication_id", "status", "created_at")
		table.Index("publication_id", "created_at")
		table.Index("publication_id", "last_name")
		table.Index("publication_id", "confirmed_at")
	})
	if err != nil {
		return err
	}

	// The sort by name, which ignores case: in the column's own collation
	// except on SQLite.
	firstName := "first_name"
	if db.From(ctx).Dialect() == db.SQLite {
		firstName += " COLLATE NOCASE"
	}

	return exec(ctx, "CREATE INDEX subscribers_publication_id_first_name_id_index "+
		"ON subscribers (publication_id, "+firstName+", id)")
}

func createIssuesTable(ctx context.Context) error {
	return schema.Create(ctx, "issues", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("publication_id").Constrained().CascadeOnDelete()
		table.Integer("number")
		table.String("subject")
		table.String("preheader").Nullable()
		table.Text("intro").Nullable()
		table.JSON("sections").Default("[]")
		table.Boolean("track_opens").Default(true)
		table.String("status").Default("draft")
		table.Timestamp("send_at").Nullable()
		table.Timestamp("sent_at").Nullable()
		table.Timestamps()

		// Each title numbers its own newsletter's issues.
		table.Unique("publication_id", "number")
		// A title's issues in the order of the Issues list's sorts.
		table.Index("publication_id", "send_at")
		table.Index("publication_id", "sent_at")
	})
}

func createSettingsTable(ctx context.Context) error {
	return schema.Create(ctx, "settings", func(table *schema.Blueprint) {
		table.ID()
		table.String("site_name")
		table.String("tagline").Nullable()
		table.String("contact_email")
		table.Boolean("comments_enabled_by_default").Default(true)
		table.Text("structured_data").Nullable()
		table.Timestamps()
	})
}
