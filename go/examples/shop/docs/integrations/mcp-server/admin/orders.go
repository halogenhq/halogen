package admin

//#region integrations/resource-access/orders
import (
	"halogenhq.dev/halogen/ai"

	"shop/admin"
	"shop/models"
)

// Orders lets an AI client read the orders, ship them and delete one, and
// keeps their notes to the panel.
func Orders() *Resource[models.Order] {
	return admin.Orders().AI(func(o *models.Order) *ai.Access {
		return ai.NewReadAccess().
			Delete().
			Action[admin.MarkAsShipped]().
			BulkAction[admin.MarkSelectedAsShipped]().
			WithoutFields(&o.Notes).
			Description("Orders awaiting shipment or already with the carrier.")
	})
}

//#endregion integrations/resource-access/orders
