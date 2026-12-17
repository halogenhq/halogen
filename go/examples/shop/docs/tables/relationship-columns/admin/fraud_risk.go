package admin

//#region tables/relationship-columns/8
import (
	"context"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// FraudRiskTable lists the orders with the risk that the store's fraud rules
// give each, computed once the rows show.
func FraudRiskTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewComputedTextColumn("fraud_risk", fraudRisk).
			Label("Fraud risk").
			Lazy(),
	)
}

// fraudRisk runs the store's fraud rules, which take a while over an order.
func fraudRisk(_ context.Context, order *models.Order) string {
	switch {
	case order.ShippingCountry == "US" || order.ShippingCountry == "CA":
		return "Low"
	case order.GiftWrap:
		return "Review"
	default:
		return "Medium"
	}
}

//#endregion tables/relationship-columns/8
