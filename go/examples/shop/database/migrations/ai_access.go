package migrations

import (
	"context"

	"go.laravel.com/schema"
)

//#region integrations/access/2

func createAccessTokensTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_access_tokens", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.String("panel")
		table.String("name")
		table.String("token_hash").Length(64)
		table.JSON("scopes")
		table.Timestamp("expires_at")
		table.Timestamp("last_used_at").Nullable()
		table.Timestamp("revoked_at").Nullable()
		table.Timestamp("created_at")

		table.Index("token_hash")
		table.Index("user_id", "created_at")
	})
}

//#endregion integrations/access/2

func createOAuthTables(ctx context.Context) error {
	if err := schema.Create(ctx, "halogen_oauth_clients", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.String("client_id").Unique()
		table.String("name")
		table.Text("client_uri").Nullable()
		table.Text("logo_uri").Nullable()
		table.JSON("redirect_uris")
		table.Boolean("is_registered")
		table.Timestamps()
	}); err != nil {
		return err
	}
	if err := schema.Create(ctx, "halogen_oauth_consents", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.ForeignULID("oauth_client_id").References("halogen_oauth_clients").CascadeOnDelete()
		table.String("resource")
		table.JSON("scopes")
		table.String("issuer").Nullable()
		table.Timestamps()

		table.Unique("user_id", "oauth_client_id", "resource")
	}); err != nil {
		return err
	}
	if err := schema.Create(ctx, "halogen_oauth_authorization_codes", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.ForeignULID("oauth_client_id").References("halogen_oauth_clients").CascadeOnDelete()
		table.String("code_hash").Length(64).Unique()
		table.Text("redirect_uri")
		table.String("code_challenge").Length(128)
		table.JSON("scopes")
		table.String("resource")
		table.Timestamp("expires_at")
		table.Timestamp("created_at")
	}); err != nil {
		return err
	}
	if err := schema.Create(ctx, "halogen_oauth_tokens", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.ForeignULID("oauth_client_id").References("halogen_oauth_clients").CascadeOnDelete()
		table.String("token_hash").Length(64).Unique()
		table.String("refresh_token_hash").Length(64).Nullable().Unique()
		table.JSON("scopes")
		table.String("resource")
		table.Timestamp("expires_at")
		table.Timestamp("refresh_expires_at").Nullable()
		table.Timestamp("revoked_at").Nullable()
		table.Timestamp("created_at")

		table.Index("user_id", "oauth_client_id")
	}); err != nil {
		return err
	}

	return schema.Create(ctx, "halogen_oauth_identities", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.String("issuer")
		table.String("tenant").Nullable()
		table.String("subject")
		table.Timestamp("created_at")

		table.Unique("issuer", "tenant", "subject")
	})
}
