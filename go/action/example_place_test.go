package action_test

import (
	"fmt"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
)

// A place of an action changes how it shows there alone.
func ExampleNewRecordAction() {
	posts := Posts().
		RecordActions(action.NewRecordAction(Publish{}).Badge().Color(schema.ColorInfo)).
		EditHeaderActions(action.NewRecordAction(Publish{}), action.NewDeleteAction())

	fmt.Println(Panel(posts).Check())
	// Output: <nil>
}

// A group shows its actions in a menu.
func ExampleNewActionGroup() {
	posts := Posts().RecordActions(
		action.NewRecordAction(Publish{}),
		action.NewActionGroup(action.NewEditAction(), action.NewDeleteAction()).Tooltip("More"),
	)

	fmt.Println(Panel(posts).Check())
	// Output: <nil>
}
