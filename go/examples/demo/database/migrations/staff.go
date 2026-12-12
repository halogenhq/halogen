package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createPublicationsTable(ctx context.Context) error {
	return schema.Create(ctx, "publications", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("slug").Unique()
		table.String("tagline").Nullable()
		table.String("logo").Nullable()
		table.String("color").Length(7).Nullable()
		table.Timestamps()
	})
}

func createUsersTable(ctx context.Context) error {
	return schema.Create(ctx, "users", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("email").Unique()
		table.Timestamp("email_verified_at").Nullable()
		table.String("password")
		table.RememberToken()
		table.String("role")
		table.Text("bio").Nullable()
		table.String("avatar").Nullable()
		table.String("locale").Length(5).Default("en")
		// The language that a writer chose in the contributors' portal, apart
		// from the admin panel's.
		table.String("portal_locale").Length(35).Nullable()
		table.String("timezone").Nullable()
		table.String("api_token").Nullable()
		// The second factors: the authenticator app's encrypted secret, the
		// last step it accepted and the recovery codes' encrypted hashes, the
		// email codes' switch, and the passkeys.
		table.Text("app_authentication_secret").Nullable()
		table.BigInteger("app_authentication_last_step").Nullable()
		table.Text("app_authentication_recovery_codes").Nullable()
		table.Boolean("has_email_authentication").Default(false)
		table.JSON("passkeys").Nullable()
		table.Timestamps()

		// The Staff list's sort and its Verified filter.
		table.Index("name")
		table.Index("email_verified_at")
	})
}

func createPublicationUserTable(ctx context.Context) error {
	return schema.Create(ctx, "publication_user", func(table *schema.Blueprint) {
		table.ForeignID("publication_id").Constrained().CascadeOnDelete()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()

		table.Unique("publication_id", "user_id")
		// A staff member's titles, which the tenant menu lists.
		table.Index("user_id")
	})
}
