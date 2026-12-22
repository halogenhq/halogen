package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"

	modals "shop/docs/actions/modals/admin"
	"shop/models"
)

type (
	// Restock adds the units that arrived to a product's stock.
	Restock = modals.Restock
	// RestockInput is how many units arrived.
	RestockInput = modals.RestockInput
)

//#region integrations/resource-access/tool-input

// Delivery is what the model reads from a delivery note.
type Delivery struct {
	Cartons int `json:"cartons"`
}

func unitsIn(delivery Delivery) RestockInput {
	return RestockInput{Quantity: delivery.Cartons * 12}
}

//#endregion integrations/resource-access/tool-input

func restockable() *Resource[models.Product] {
	//#region integrations/resource-access/describe-action
	return Products().
		RecordActions(action.NewRecordAction(Restock{})).
		AI(func(*models.Product) *ai.Access {
			return ai.NewReadAccess().ActionWith[Restock](ai.NewActionTool().
				Description("Add a delivery to the stock. A carton holds 12 units.").
				Input(unitsIn))
		})
	//#endregion integrations/resource-access/describe-action
}
