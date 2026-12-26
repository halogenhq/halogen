package admin

import (
	"context"
	"fmt"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// SaleTable compares each sale price with the regular price.
func SaleTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/icon-column/progress-column-3
		table.NewProgressColumn(&p.SalePrice).
			Max(&p.Price).
			Placeholder("Not on sale"),
		//#endregion tables/icon-column/progress-column-3
	)
}

// KeptStockTable shows the stock against the most that the warehouse keeps.
func KeptStockTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/icon-column/progress-column-4
		table.NewProgressColumn(&p.Stock).MaxFunc(func(p *models.Product) float64 {
			if p.StockLevels == nil {
				return 0
			}

			return float64(p.StockLevels.V[1])
		}),
		//#endregion tables/icon-column/progress-column-4
	)
}

// StockColorsTable draws a low stock in red and a good one in green.
func StockColorsTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/icon-column/progress-column-5
		table.NewProgressColumn(&p.Stock).
			MaxValue(100).
			Color(schema.ColorDanger).
			Thresholds(
				table.ProgressThreshold(20, schema.ColorWarning),
				table.ProgressThreshold(50, schema.ColorSuccess),
			),
		//#endregion tables/icon-column/progress-column-5
	)
}

// CostWarningTable warns as a product's cost nears its price.
func CostWarningTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/icon-column/progress-column-6
		table.NewProgressColumn(&p.Cost).Max(&p.Price).Placeholder("No cost yet").LowerIsBetter(),
		//#endregion tables/icon-column/progress-column-6
	)
}

// RunningLowTable says which products run low.
func RunningLowTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/icon-column/progress-column-7
		table.NewProgressColumn(&p.Stock).
			MaxValue(100).
			DescriptionFunc(func(_ context.Context, p *models.Product) string {
				if p.Stock < 30 {
					return "Running low"
				}

				return ""
			}),
		//#endregion tables/icon-column/progress-column-7
	)
}

// LoyaltyTable shows each customer's orders toward the tenth.
func LoyaltyTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		//#region tables/icon-column/progress-column-8
		table.NewCountProgressColumn(&c.Orders).Label("Loyalty").MaxValue(10),
		//#endregion tables/icon-column/progress-column-8
	)
}

// SpentTable shows what each customer has spent toward free shipping.
func SpentTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		//#region tables/icon-column/progress-column-9
		table.NewSumProgressColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Spent").MaxValue(1_000),
		//#endregion tables/icon-column/progress-column-9
	)
}

// StockDetails explains the amount on hover or focus.
func StockDetails(p *models.Product) *table.Table {
	return table.New(
		//#region tables/progress-column/tooltip
		table.NewProgressColumn(&p.Stock).MaxValue(100).
			TooltipFunc(func(_ context.Context, p *models.Product) string {
				return fmt.Sprintf("%d units in stock", p.Stock)
			}),
	//#endregion tables/progress-column/tooltip
	)
}
