package admin

import (
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// StockInfolist shows the stock toward the 100 units that a shelf holds.
func StockInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/progress-entry-1
		entries.NewProgressEntry(&p.Stock).MaxValue(100),
		//#endregion infolists/icon-entry/progress-entry-1
	)
}

// CostInfolist shows how much of a product's price its cost takes, to the
// users who may see a cost.
func CostInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/progress-entry-3
		entries.NewProgressEntry(&p.Cost).Max(&p.Price).VisibleFor(policies.ViewProductCost),
		//#endregion infolists/icon-entry/progress-entry-3
	)
}

// KeptStockInfolist shows the stock against the most that the warehouse
// keeps.
func KeptStockInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/progress-entry-4
		entries.NewProgressEntry(&p.Stock).MaxFunc(func(p *models.Product) float64 {
			if p.StockLevels == nil {
				return 0
			}

			return float64(p.StockLevels.V[1])
		}),
		//#endregion infolists/icon-entry/progress-entry-4
	)
}

// StockColorsInfolist draws a low stock in red and a good one in green.
func StockColorsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/progress-entry-5
		entries.NewProgressEntry(&p.Stock).
			MaxValue(100).
			Color(schema.ColorDanger).
			Thresholds(
				table.ProgressThreshold(20, schema.ColorWarning),
				table.ProgressThreshold(50, schema.ColorSuccess),
			),
		//#endregion infolists/icon-entry/progress-entry-5
	)
}

// LoyaltyInfolist shows a customer's orders toward the tenth.
func LoyaltyInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/progress-entry-6
		entries.NewCountProgressEntry(&c.Orders).Label("Loyalty").MaxValue(10),
		//#endregion infolists/icon-entry/progress-entry-6
	)
}

// SpentInfolist shows what a customer has spent toward free shipping.
func SpentInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/progress-entry-7
		entries.NewSumProgressEntry(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Spent").MaxValue(1_000),
		//#endregion infolists/icon-entry/progress-entry-7
	)
}

// MarginWarningInfolist warns as the cost nears the price.
func MarginWarningInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/color-and-progress-entries/lower-is-better
		entries.NewProgressEntry(&p.Cost).
			Max(&p.Price).
			LowerIsBetter().
			VisibleFor(policies.ViewProductCost),
		//#endregion infolists/color-and-progress-entries/lower-is-better
	)
}
