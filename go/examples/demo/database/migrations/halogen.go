package migrations

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

func createActivityLogTable(ctx context.Context) error {
	return schema.Create(ctx, "activity_log", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Nullable().Constrained().NullOnDelete()
		table.String("panel")
		table.String("resource").Nullable()
		table.String("record_key").Nullable()
		table.Text("record_title").Nullable()
		table.String("event")
		table.String("batch").Nullable()
		table.String("tenant").Nullable()
		table.JSON("origin").Nullable()
		table.JSON("changes")
		table.ULID("restored_from").Nullable()
		table.Timestamp("created_at")

		table.Index("panel", "resource", "record_key", "created_at")
		table.Index("user_id", "created_at")
		table.Index("batch")
	})
}

func createNotificationsTable(ctx context.Context) error {
	return schema.Create(ctx, "notifications", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.JSON("data")
		table.Timestamp("read_at").Nullable()
		table.Timestamp("created_at")

		table.Index("user_id", "created_at", "id")
		table.Index("user_id", "read_at")
	})
}

func createSavedViewsTable(ctx context.Context) error {
	return schema.Create(ctx, "saved_views", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.String("panel")
		table.String("resource")
		table.String("name")
		table.JSON("state")
		table.Boolean("shared").Default(false)
		table.Boolean("is_default").Default(false)
		table.Timestamps()

		table.Index("user_id")
		table.Index("panel", "resource", "user_id")
	})
}

func createDashboardLayoutsTable(ctx context.Context) error {
	return schema.Create(ctx, "dashboard_layouts", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.String("panel")
		table.String("dashboard")
		table.JSON("widgets")
		table.Timestamps()

		table.Unique("user_id", "panel", "dashboard")
	})
}

// Each write records its row in its own transaction, so a chunk that runs again after its worker stopped skips them.
func createImportedRowsTable(ctx context.Context) error {
	return schema.Create(ctx, "imported_rows", func(table *schema.Blueprint) {
		table.String("import_id").Length(26)
		table.BigInteger("line")

		table.Primary("import_id", "line")
	})
}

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

func createDiscussionMutesTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_discussion_mutes", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.String("panel").Length(64)
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		// Null for a user who gets no email of the discussions.
		table.ForeignULID("thread_id").Nullable().References("halogen_discussion_messages").CascadeOnDelete()
		table.Timestamp("created_at")

		table.Unique("user_id", "panel", "thread_id")
		table.Index("thread_id")
	})
}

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

func createConversationsTables(ctx context.Context) error {
	if err := schema.Create(ctx, "halogen_conversations", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.String("panel")
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.Text("title")
		table.ULID("running_message_id").Nullable()
		table.Timestamp("last_message_at")
		table.Timestamps()

		table.Index("user_id", "panel", "last_message_at")
	}); err != nil {
		return err
	}

	if err := schema.Create(ctx, "halogen_conversation_messages", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignULID("conversation_id").References("halogen_conversations").CascadeOnDelete()
		table.Integer("position")
		table.String("role").Length(16)
		table.String("status").Length(32)
		table.LongText("parts")
		table.LongText("steps")
		table.BigInteger("input_tokens").Default(0)
		table.BigInteger("output_tokens").Default(0)
		table.Timestamps()

		table.Unique("conversation_id", "position")
	}); err != nil {
		return err
	}

	// The tokens that each step spent, which a day's budget sums, and which a deleted conversation keeps.
	return schema.Create(ctx, "halogen_conversation_tokens", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.BigInteger("tokens")
		table.Timestamp("created_at")

		table.Index("user_id", "created_at")
	})
}

func createScreensTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_screens", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.String("panel")
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.Text("title")
		table.LongText("screen")
		table.Boolean("shared").Default(false)
		table.Boolean("pinned").Default(false)
		table.Timestamps()

		table.Index("panel", "user_id")
		table.Index("panel", "shared")
	})
}
