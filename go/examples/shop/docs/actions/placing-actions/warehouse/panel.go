// Package warehouse holds the second panel of the Go edition's page "Place
// actions on pages" (docs/go/actions/placing-actions.md).
package warehouse

//#region actions/placing-actions/6
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel is the warehouse's, whose packers ship the orders and add packing
// notes to them, but don't delete them.
func Panel() *halogen.Panel[models.User] {
	orders := admin.Orders().RecordActions(
		action.NewRecordAction(admin.MarkAsShipped{}),
		action.NewEditAction().Label("Add a packing note"),
	)

	return halogen.NewPanel("warehouse", policies.ViewPanel).
		Renderer(react.New()).
		Resources(orders, admin.Customers())
}

//#endregion actions/placing-actions/6
