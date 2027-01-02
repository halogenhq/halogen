package admin

import (
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

//#region tables/saved-views/tabs-badge

// PendingTab counts the orders that wait for payment.
func PendingTab(o *models.Order) *table.Tab {
	return table.NewTab("pending").
		Filter(&o.Status, models.OrderStatusPending).
		Icon(schema.IconClock).
		BadgeCount().
		BadgeColor(schema.ColorWarning)
}

//#endregion tables/saved-views/tabs-badge

//#region tables/saved-views/tabs-2

// ToShipTab keeps the orders that still wait to leave the warehouse.
func ToShipTab(o *models.Order) *table.Tab {
	return table.NewTab("to_ship").
		Label("Waiting to ship").
		Constraint(&o.Status, table.IsOneOf(models.OrderStatusPending, models.OrderStatusProcessing)).
		Constraint(&o.ShippedAt, table.IsNull())
}

//#endregion tables/saved-views/tabs-2

//#region tables/saved-views/tabs-bounds

// MediumTab keeps the orders from $100 to below $500.
func MediumTab(o *models.Order) *table.Tab {
	return table.NewTab("medium").
		Label("$100 to $500").
		Constraint(&o.Total, table.IsAtLeast(numeric.MustParse("100"))).
		Constraint(&o.Total, table.IsBelow(numeric.MustParse("500")))
}

// LargeTab keeps the orders of $500 and more.
func LargeTab(o *models.Order) *table.Tab {
	return table.NewTab("large").
		Label("$500 and more").
		Constraint(&o.Total, table.IsAtLeast(numeric.MustParse("500")))
}

//#endregion tables/saved-views/tabs-bounds

//#region tables/saved-views/tabs-visible-for

// MissingCostTab keeps the products without a cost, for the admins who see costs.
func MissingCostTab(p *models.Product) *table.Tab {
	return table.NewTab("missing_cost").
		Filter(&p.Cost, nil).
		VisibleFor(policies.ViewProductCost)
}

//#endregion tables/saved-views/tabs-visible-for
