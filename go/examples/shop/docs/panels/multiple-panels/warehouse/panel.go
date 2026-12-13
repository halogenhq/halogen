// Package warehouse holds the warehouse's panel of the Go edition's page
// "Run several panels" (docs/go/panels/multiple-panels.md).
package warehouse

//#region panels/multiple-panels/1
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel returns the warehouse's panel at /warehouse, where the whole team
// packs and ships the orders, and which opens on their list.
func Panel() *halogen.Panel[models.User] {
	orders := admin.Orders()

	return halogen.NewPanel("warehouse", policies.ViewPanel()).
		Renderer(react.New()).
		TopNavigation().
		HomeURLFunc(func(ctx context.Context, _ *models.User) (string, error) {
			return orders.IndexURL(ctx)
		}).
		Resources(orders, admin.Customers())
}

//#endregion panels/multiple-panels/1
