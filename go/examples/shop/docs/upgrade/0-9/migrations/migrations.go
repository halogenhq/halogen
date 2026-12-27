// Package migrations holds the migrations of docs/prologue/upgrade/0-9.md.
package migrations

import "go.laravel.com/db"

// All are the migrations as make:migration lists them.
var All = []db.Migration{
	{Name: "2026_12_28_090000_add_answers_to_halogen_discussion_messages_table", Run: addAnswersToHalogenDiscussionMessagesTable},
}
