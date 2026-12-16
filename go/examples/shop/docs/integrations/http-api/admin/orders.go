package admin

//#region integrations/http-api/3
import (
	"halogenhq.dev/halogen/api"

	"shop/admin"
	"shop/models"
)

// Orders lets the warehouse's script read the orders, correct their notes
// and ship them.
func Orders() *Resource[models.Order] {
	return admin.Orders().API(func(o *models.Order) *api.Access {
		return api.NewReadAccess().
			Update().
			Action[admin.MarkAsShipped]().
			BulkAction[admin.MarkSelectedAsShipped]().
			RelationManager(&o.Items).
			WithoutFields(&o.UserID).
			Description("The customers' orders, which the warehouse ships.")
	})
}

//#endregion integrations/http-api/3
