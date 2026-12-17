// Package admin holds the orders that AI clients and scripts reach, of the
// Go edition's page "Resource definition" (docs/go/resources/definition.md).
package admin

//#region resources/definition/3
import (
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"

	"shop/admin"
	"shop/models"
)

// Orders lets AI clients read the orders and run Mark as shipped, and
// scripts read them, never with their notes.
func Orders() *Resource[models.Order] {
	return admin.Orders().
		AI(func(o *models.Order) *ai.Access {
			return ai.NewReadAccess().
				Action[admin.MarkAsShipped]().
				WithoutFields(&o.Notes).
				Description("The shop's orders, which the team ships.")
		}).
		API(func(o *models.Order) *api.Access {
			return api.NewReadAccess().WithoutFields(&o.Notes)
		})
}

//#endregion resources/definition/3
