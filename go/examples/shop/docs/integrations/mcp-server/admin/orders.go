package admin

//#region integrations/mcp-server/3
import (
	"halogenhq.dev/halogen/mcp"

	"shop/admin"
	"shop/models"
)

// Orders lets an AI client read the orders, ship them and delete one, and
// keeps their notes to the panel.
func Orders() *Resource[models.Order] {
	return admin.Orders().MCP(func(o *models.Order) *mcp.Access {
		return mcp.NewReadAccess().
			Delete().
			Action[admin.MarkAsShipped]().
			BulkAction[admin.MarkSelectedAsShipped]().
			WithoutFields(&o.Notes).
			Description("Orders awaiting shipment or already with the carrier.")
	})
}

//#endregion integrations/mcp-server/3
