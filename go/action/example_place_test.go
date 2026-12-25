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

// The policy's Update decides who sees Edit, which opens in a modal over the list.
func ExampleNewEditAction() {
	posts := Posts().RecordActions(action.NewEditAction().InModal())

	fmt.Println(Panel(posts).Check())
	// Output: <nil>
}

// Delete asks before it runs, in words that a resource may set.
func ExampleNewDeleteAction() {
	posts := Posts().
		RecordActions(action.NewDeleteAction().ModalHeading("Delete this post?")).
		ToolbarActions(action.NewDeleteBulkAction())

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
