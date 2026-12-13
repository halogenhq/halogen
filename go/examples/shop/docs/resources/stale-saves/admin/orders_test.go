package admin

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestASaveCountsItselfAndAStaleOneConflicts(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(Orders())
		options.Packages = []laravel.Package{react.New(), panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	const list = "/admin/orders"
	edit := list + "/" + order.Number + "/edit"
	browser := client.ActingAs(&staff).Client.From(edit)
	opened := browser.Get(edit).AssertOK().AssertProp("record.version", order.LockVersion)
	orders := halogentest.ResourceAt(list).SubmittedFrom(t, opened)
	input := halogentest.ReadFormPage(t, opened).Submitted()
	input["version"] = order.LockVersion
	input["notes"] = "Gift wrap"
	orders.Update(t, browser, order.Number, input).AssertRedirect(edit)
	input["notes"] = "Leave at the door"
	orders.Update(t, browser, order.Number, input).AssertFlash("conflict.theirs.notes", "Gift wrap")
	saved, err := model.Query[models.Order]().WhereEq("id", order.ID).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if saved.LockVersion != order.LockVersion+1 || saved.Notes == nil || *saved.Notes != "Gift wrap" {
		t.Fatalf("expected one save, got version %d and notes %v", saved.LockVersion, saved.Notes)
	}
}
