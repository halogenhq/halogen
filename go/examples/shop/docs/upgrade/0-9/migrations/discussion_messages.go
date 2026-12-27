// Package migrations holds the migrations of docs/prologue/upgrade/0-9.md.
package migrations

//#region upgrade/0-9/discussion-answers
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// AddAnswersToDiscussionMessagesTable gives the messages the columns of the
// assistant's answers.
var AddAnswersToDiscussionMessagesTable = db.Migration{
	Name: "2026_12_27_090000_add_answers_to_halogen_discussion_messages_table",
	Run: func(ctx context.Context) error {
		return schema.Alter(ctx, "halogen_discussion_messages", func(table *schema.Blueprint) {
			table.ULID("answers_id").Nullable()
			table.String("answer_status").Length(16).Nullable()
			table.JSON("answer_read").Nullable()
		})
	},
}

//#endregion upgrade/0-9/discussion-answers
