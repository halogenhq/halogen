package migrations

//#region upgrade/0-9/discussion-answers
import (
	"context"

	"go.laravel.com/schema"
)

func addAnswersToHalogenDiscussionMessagesTable(ctx context.Context) error {
	return schema.Alter(ctx, "halogen_discussion_messages", func(table *schema.Blueprint) {
		table.ULID("answers_id").Nullable()
		table.String("answer_status").Length(16).Nullable()
		table.JSON("answer_read").Nullable()
	})
}

//#endregion upgrade/0-9/discussion-answers
