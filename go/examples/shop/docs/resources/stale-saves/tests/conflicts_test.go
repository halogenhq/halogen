// Package tests holds the test of the Go edition's page "Handle concurrent
// edits" (docs/go/resources/stale-saves.md).
package tests

//#region resources/stale-saves/4
import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"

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
	orders := halogentest.ResourceAt(list).SubmittedFrom(t, opened)
	input := halogentest.ReadFormPage(t, opened).Submitted()
	input["version"] = opened.Prop[any]("record.version")

	input["notes"] = "Gift wrap"
	orders.Update(t, client.ActingAs(&olivia).Client.From(edit), order.Number, input).AssertRedirect(edit)

	input["notes"] = "Leave at the door"
	orders.Update(t, client.ActingAs(&sam).Client.From(edit), order.Number, input).
		AssertFlash("conflict.theirs.notes", "Gift wrap")
	client.AssertDatabaseHas("orders", db.Values{"id": order.ID, "notes": "Gift wrap"})
}

//#endregion resources/stale-saves/4
