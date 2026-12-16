package admin

//#region extending/render-hooks/4
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which counts the orders that wait to ship
// in the topbar of each member who may list the orders.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		RenderHooks(
			OrdersToShip(schema.RenderHookTopbarEnd).
				PropsFunc(ordersToShip).
				VisibleFor(policies.ViewAnyOrders),
		).
		AssetModules(
			halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
				Components("OrdersToShip"),
		)
}

// ordersToShip counts the pending and processing orders.
func ordersToShip(ctx context.Context, _ *models.User, _ halogen.HookPage) (any, error) {
	open := []models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing}
	count, err := model.Query[models.Order]().WhereIn("status", open).Count(ctx)
	if err != nil {
		return nil, err
	}

	return OrdersToShipProps{Count: count}, nil
}

//#endregion extending/render-hooks/4

var panels = halogen.For[models.User]()
