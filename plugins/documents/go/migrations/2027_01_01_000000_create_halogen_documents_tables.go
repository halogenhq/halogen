package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createDocumentsTables(ctx context.Context) error {
	err := schema.Create(ctx, "halogen_documents", func(table *schema.Blueprint) {
		table.ID()
		table.String("document").Length(64)
		table.String("record_type").Length(100)
		table.String("record_key").Length(64)
		// "" for a panel without tenants and for a document without a key,
		// since a unique index takes no NULL as equal to another.
		table.String("tenant").Length(64).Default("")
		table.String("document_key").Length(64).Default("")
		table.BigInteger("version")
		table.String("disk")
		table.String("path")
		table.String("name")
		table.BigInteger("size")
		table.String("made_by").Nullable()
		table.Timestamps()
		table.Unique("document", "record_type", "record_key", "tenant", "document_key", "version").
			Name("halogen_documents_version_unique")
		table.Index("record_type", "record_key")
		table.Index("tenant")
	})
	if err != nil {
		return err
	}

	return schema.Create(ctx, "halogen_document_sends", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("document_id").References("halogen_documents").CascadeOnDelete()
		table.String("recipient")
		table.String("sent_by").Nullable()
		table.Timestamps()
	})
}
