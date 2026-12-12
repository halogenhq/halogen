package tests

//#region testing/resources/7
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
	view := client.ActingAs(&staff).Get("/admin/orders/" + order.Number).
		AssertOK().AssertInertia("Halogen/Resources/View")
	halogentest.ReadInfolist(t, view).
		AssertInfolistEntryState("number", order.Number).
		AssertInfolistEntryExists("shipped_at")
	halogentest.AssertHeaderActionVisible(t, view, "edit")
}

//#endregion testing/resources/7
