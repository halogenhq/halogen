package admin

//#region infolists/sparkline-entry/loaded
import (
	"context"

	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// VisitsInfolist draws how many people look at a product each day.
func VisitsInfolist(*models.Product) *entries.Infolist {
	return entries.New(
		entries.NewLoadedSparklineEntry("views", func(p *models.Product) int64 { return p.ID }, dailyViews).
			Label("Visits a day").
			Placeholder("No visits yet"),
	)
}

// dailyViews asks the analytics service for the visits of the products, by
// their IDs.
func dailyViews(ctx context.Context, products []int64) (map[int64][]float64, error) {
	return httpclient.JSON(products).PostJSON[map[int64][]float64](ctx, "https://analytics.example/daily-views")
}

//#endregion infolists/sparkline-entry/loaded
