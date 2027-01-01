package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createEmailTextsTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_email_texts", func(table *schema.Blueprint) {
		table.ID()
		table.String("email")
		// The key of the texts' tenant, or "" for the application's, since a
		// unique index takes no NULL as equal to another.
		table.String("tenant").Default("")
		table.String("locale").Length(35)
		table.Text("subject")
		table.MediumText("body")
		table.BigInteger("revision").Default(1)
		table.Timestamps()
		table.Unique("tenant", "email", "locale")
	})
}
