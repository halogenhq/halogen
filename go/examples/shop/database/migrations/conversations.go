package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createConversationsTables(ctx context.Context) error {
	if err := schema.Create(ctx, "halogen_conversations", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		// MySQL and MariaDB index a key of 3072 bytes at most.
		table.String("panel").Length(64)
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
