package admin

//#region resources/labels-and-urls/8
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lists every order at /admin/orders and the packing queue at
// /admin/packing-queue.
func Panel() *halogen.Panel[models.User] {
	orders := Orders()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(orders, PackingQueue(orders))
}

// PackingQueueURL returns the URL of the packing queue's list in the panel
// of the request on ctx.
func PackingQueueURL(ctx context.Context) (string, error) {
	return PackingQueue(Orders()).IndexURL(ctx)
}

func queueIn(ctx context.Context, panel *halogen.Panel[models.User]) (string, error) {
	return PackingQueue(Orders()).IndexURLIn(ctx, panel)
}

//#endregion resources/labels-and-urls/8

//#region resources/labels-and-urls/hidden

func hiddenOrders() *halogen.Resource[models.Order, models.User] {
	return Orders().WithoutNavigation()
}

//#endregion resources/labels-and-urls/hidden
