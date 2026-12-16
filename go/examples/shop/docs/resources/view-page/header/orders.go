// Package admin holds the orders resource of the Go edition's page "Add a
// View page" (docs/go/resources/view-page.md) with the View page's own
// header actions.
package admin

//#region resources/view-page/4
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders offers an order's packing slip beside Edit on its View page.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		ViewHeaderActions(packingSlip(), action.NewEditAction()).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// packingSlip is the order's packing slip, which the store's site renders
// for printing.
func packingSlip() *action.URLAction[models.Order] {
	return action.NewURLAction[models.Order]("Packing slip").
		Icon(schema.IconPrinter).
		URLFunc(func(_ context.Context, o *models.Order) (string, error) {
			return fmt.Sprintf("/orders/%s/packing-slip", o.Number), nil
		}).
		OpenURLInNewTab()
}

//#endregion resources/view-page/4

var panels = halogen.For[models.User]()
