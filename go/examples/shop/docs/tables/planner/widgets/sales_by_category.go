// Package widgets holds the widget sample of the page "Planner" (docs/tables/planner.md).
package widgets

//#region tables/planner/widget
import (
	"context"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// SalesByCategory is the month's sales, in a row for each category.
type SalesByCategory struct{}

// Heading returns the planner's heading.
func (SalesByCategory) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Sales by category"
}

// Content returns the products' planner.
func (SalesByCategory) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.PlannerWidget[models.Product], error) {
	return widgets.NewPlannerWidget[models.Product]().View(schema.PlannerViewMonth), nil
}

//#endregion tables/planner/widget
