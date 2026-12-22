package admin

import (
	"context"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/icon-column/sparkline-column-1

// OrdersPerMonthTable draws how each customer's orders come in.
func OrdersPerMonthTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		table.NewSparklineColumn(&c.Orders, "placed_at").
			Per(schema.IntervalMonth).
			Last(12).
			Label("Orders per month"),
	)
}

//#endregion tables/icon-column/sparkline-column-1

// SpentPerMonthTable draws what each customer spends.
func SpentPerMonthTable(c *models.Customer) *table.Table {
	return table.New(
		//#region tables/icon-column/sparkline-column-2
		table.NewSparklineColumn(&c.Orders, "placed_at").
			Sum("total").
			Per(schema.IntervalMonth).
			Last(12).
			Label("Spent per month"),
		//#endregion tables/icon-column/sparkline-column-2
	)
}

// ViewsTable draws the visits that the analytics service counts.
func ViewsTable(*models.Product) *table.Table {
	return table.New(
		//#region tables/icon-column/sparkline-column-3
		table.NewLoadedSparklineColumn("views", func(p *models.Product) int64 { return p.ID }, dailyViews).
			Placeholder("No visits yet"),
		//#endregion tables/icon-column/sparkline-column-3
	)
}

func dailyViews(_ context.Context, products []int64) (map[int64][]float64, error) {
	views := make(map[int64][]float64, len(products))
	for _, id := range products {
		views[id] = make([]float64, 30)
	}

	return views, nil
}
