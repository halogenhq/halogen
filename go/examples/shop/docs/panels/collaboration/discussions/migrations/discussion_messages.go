// Package migrations creates the discussions' table as halogen:install
// --discussions writes it for docs/panels/collaboration.md.
package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All creates the halogen_discussion_messages table.
var All = []db.Migration{{Name: "2026_12_13_093000_create_halogen_discussion_messages_table", Run: createDiscussionMessagesTable}}

func createDiscussionMessagesTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_discussion_messages", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		// MySQL and MariaDB index a key of 3072 bytes and name an index in 64
		// characters at most.
		table.String("panel").Length(64)
		table.String("context_type").Length(128)
		table.String("context_key")
		table.ULID("parent_id").Nullable()
		table.ForeignID("user_id").Nullable().Constrained().NullOnDelete()
		table.Text("body")
		table.JSON("mentions")
		// Of the assistant's answers alone.
		table.ULID("answers_id").Nullable()
		table.String("answer_status").Length(16).Nullable()
		table.JSON("answer_read").Nullable()
		table.Timestamp("edited_at").Nullable()
		table.Timestamp("deleted_at").Nullable()
		table.Timestamp("created_at")

		table.Index("panel", "context_type", "context_key", "id").Name("halogen_discussion_messages_context_index")
		table.Index("parent_id")
	})
}
