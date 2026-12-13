// Package tests holds the tests of the Go edition's page "Test events,
// notifications and collaboration"
// (docs/go/testing/events-and-notifications.md).
package tests

//#region testing/events-and-notifications/1
import (
	"fmt"
	"slices"
	"testing"

	"go.laravel.com/eventtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAMoveAndAShipmentLeaveTheirEvents(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	order := client.Create(factories.Order)
	browser := client.ActingAs(&staff).Client
	page := fmt.Sprintf("/admin/customers/%d/edit", customer.ID)
	input := halogentest.ReadFormPage(t, browser.Get(page)).Submitted()
	input["country"] = "Japan"

	events := eventtest.New(client)
	halogentest.ResourceAt("/admin/customers").Update(t, browser, customer.ID, input).AssertRedirect(page)
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool {
		change, ok := e.Change("country")
		return e.Actor == fmt.Sprint(staff.ID) && ok && string(change.New) == `"Japan"`
	})

	halogentest.CallAction(browser.From("/admin/orders"), "/admin/orders/"+order.Number, "mark-as-shipped", nil).
		AssertRedirect("/admin/orders")
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Resource == "orders" && slices.ContainsFunc(e.Changes, func(change halogen.FieldChange) bool {
			return change.Field == "status" && string(change.New) == `"shipped"`
		})
	})
}

//#endregion testing/events-and-notifications/1
