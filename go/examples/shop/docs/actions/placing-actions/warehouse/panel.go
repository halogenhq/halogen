// Package warehouse holds the warehouse panel for docs/actions/index.md.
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

// Panel is the warehouse's, whose packers ship and edit the orders, but don't
// delete them.
func Panel() *halogen.Panel[models.User] {
	orders := admin.Orders().RecordActions(
		action.NewRecordAction(admin.MarkAsShipped{}),
		action.NewEditAction(),
	)

	return halogen.NewPanel("warehouse", policies.ViewPanel).
		Renderer(react.New()).
		Resources(orders, admin.Customers())
}

//#endregion actions/placing-actions/6
