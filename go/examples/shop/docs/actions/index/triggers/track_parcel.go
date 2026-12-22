package admin

//#region actions/index/new-tab
import (
	"context"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TrackParcel opens the carrier's page for a shipped order.
func TrackParcel() *action.URLAction[models.Order] {
	return action.NewURLAction[models.Order]("Track parcel").
		Icon(schema.IconMapPin).
		URLFunc(func(_ context.Context, order *models.Order) (string, error) {
			return "https://carrier.example/track/" + order.Number, nil
		}).
		VisibleFunc(func(order *models.Order) bool { return order.Status == models.OrderStatusShipped }).
		OpenURLInNewTab()
}

//#endregion actions/index/new-tab
