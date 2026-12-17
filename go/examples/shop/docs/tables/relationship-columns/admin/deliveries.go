package admin

//#region tables/relationship-columns/10
import (
	"context"

	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// DeliveryTable lists the orders with where the carrier has each.
func DeliveryTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewLoadedTextColumn("delivery", func(o *models.Order) string { return o.Number }, deliveries).
			Placeholder("Not with the carrier"),
	)
}

// deliveries asks the carrier where the orders numbered numbers are, in one
// request, and returns its answers by number.
func deliveries(ctx context.Context, numbers []string) (map[string]string, error) {
	return httpclient.JSON(numbers).PostJSON[map[string]string](ctx, "https://api.carrier.example/tracking")
}

//#endregion tables/relationship-columns/10
