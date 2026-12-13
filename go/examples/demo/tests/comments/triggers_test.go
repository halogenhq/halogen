package comments

import (
	"strconv"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The queue's rows offer Approve and Mark as spam as icon buttons in their
// colors, joined, and its selection bar names the same decisions by their
// labels alone, beside the built-in bulk actions.
func TestTheQueuesDecisionsAreIconButtonsAndItsBulkActionsLabels(t *testing.T) {
	client := tests.New(t)
	moderator := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "moderator")

	list := moderator.Get(queue).AssertOK().
		AssertProp("resource.table.recordActions.0.buttonGroup", true)
	for i, want := range []struct{ name, icon, color string }{{"approve", "check", "success"}, {"mark-as-spam", "shield-x", "warning"}} {
		at := "resource.table.recordActions.0.group." + strconv.Itoa(i)
		list.AssertProp(at+".name", want.name).
			AssertProp(at+".view", "iconButton").
			AssertProp(at+".icon", want.icon).
			AssertProp(at+".color", want.color)
	}
	for i, name := range []string{"approve-selected", "mark-selected-as-spam"} {
		at := "resource.table.toolbarActions.0.group." + strconv.Itoa(i)
		list.AssertProp(at+".name", name).AssertPropMissing(at + ".icon")
	}
}
