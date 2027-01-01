// Package tests holds the test of the page "Lifecycle hooks and writes"
// (docs/resources/lifecycle-hooks.md).
package tests

//#region resources/lifecycle-hooks/stale-saves-4
import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/tests"
)

func TestASaveAnotherSaveOvertookWritesNothing(t *testing.T) {
	client := tests.New(t)
	olivia := client.Create(factories.User)
	sam := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	const list = "/admin/orders"
	edit := list + "/" + order.Number + "/edit"
	opened := client.ActingAs(&sam).Get(edit).AssertOK()
	orders := halogentest.ResourceAt(list).SubmittedFrom(t, opened).
		AtVersion(opened.Prop[schema.RecordVersion]("record.$version"))
	input := halogentest.ReadFormPage(t, opened).Submitted()

	input["notes"] = "Gift wrap"
	orders.Update(t, client.ActingAs(&olivia).Client.From(edit), order.Number, input).AssertRedirect(edit)

	input["notes"] = "Leave at the door"
	orders.Update(t, client.ActingAs(&sam).Client.From(edit), order.Number, input).
		AssertFlash("conflict.theirs.notes", "Gift wrap")
	client.AssertDatabaseHas("orders", db.Values{"id": order.ID, "notes": "Gift wrap"})
}

//#endregion resources/lifecycle-hooks/stale-saves-4
