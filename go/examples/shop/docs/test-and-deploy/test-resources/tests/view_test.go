package tests

//#region test-and-deploy/test-resources/7
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestTheViewPageShowsTheOrder(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	view := client.ActingAs(&staff).Get("/admin/orders/" + order.Number).AssertOK()
	halogentest.ReadInfolist(t, view).
		AssertInfolistEntryState("number", order.Number).
		AssertInfolistEntryExists("shipped_at")
	halogentest.AssertHeaderActionVisible(t, view, "edit")
}

//#endregion test-and-deploy/test-resources/7
