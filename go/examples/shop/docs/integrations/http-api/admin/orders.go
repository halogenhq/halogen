package admin

//#region integrations/http-api/3
import (
	"halogenhq.dev/halogen/api"

	"shop/models"
)

// orders lets the warehouse's script read the orders, correct their notes
// and ship them.
func orders() *Resource[models.Order] {
	return Orders().API(func(o *models.Order) *api.Access {
		return api.NewReadAccess().
			Update().
			Action[MarkAsShipped]().
			BulkAction[MarkSelectedAsShipped]().
			RelationManager(&o.Items).
			WithoutFields(&o.UserID).
			Description("The customers' orders, which the warehouse ships.")
	})
}

//#endregion integrations/http-api/3
