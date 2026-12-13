// Package migrations creates the drafts' table as halogen:install
// --collaboration writes it, of the Go edition's page "Write rich text
// together" (docs/go/realtime/collaborative-editing.md).
package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// All creates the halogen_collaboration_drafts table.
var All = []db.Migration{{Name: "2026_12_13_092000_create_halogen_collaboration_drafts_table", Run: createCollaborationDraftsTable}}

func createCollaborationDraftsTable(ctx context.Context) error {
	err := schema.Create(ctx, "halogen_collaboration_drafts", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		// MySQL and MariaDB index a key of 3072 bytes and name an index in 64
		// characters at most.
		table.String("panel").Length(64)
		table.String("resource").Length(128)
		table.String("record_key")
		table.String("field")
		table.Binary("state")
		table.BigInteger("version")
		table.Timestamps()

		table.Unique("panel", "resource", "record_key", "field").Name("halogen_collaboration_drafts_record_field_unique")
		table.Index("panel", "updated_at")
	})
	if err != nil {
		return err
	}

	// A binary column is a blob on MySQL and MariaDB, which holds 64 KB, and a
	// long article's state with its history outgrows it.
	if dialect := db.From(ctx).Dialect(); dialect == db.MySQL || dialect == db.MariaDB {
		_, err = db.Exec(ctx, "ALTER TABLE halogen_collaboration_drafts MODIFY state longblob NOT NULL")
	}

	return err
}
