package admin

//#region infolists/text-entry/delivery
import (
	"context"

	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// DeliveryInfolist shows an order's number with where the carrier has it.
func DeliveryInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&o.Number),
		entries.NewLoadedTextEntry("delivery", func(o *models.Order) string { return o.Number }, deliveries).
			Placeholder("Not with the carrier"),
	)
}

// deliveries asks the carrier where the orders are, by their numbers.
func deliveries(ctx context.Context, numbers []string) (map[string]string, error) {
	return httpclient.JSON(numbers).PostJSON[map[string]string](ctx, "https://api.carrier.example/tracking")
}

//#endregion infolists/text-entry/delivery
