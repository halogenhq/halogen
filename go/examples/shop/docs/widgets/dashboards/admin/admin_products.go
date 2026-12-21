package admin

import (
	"time"

	"halogenhq.dev/halogen/widgets"

	"shop/models"
	"shop/policies"
)

//#region widgets/dashboards/widgets-3

// AdminProducts shows the stock levels above the list to the users whom
// CreateProduct allows, the admins, and reloads them every minute.
func AdminProducts() *Resource[models.Product] {
	return Products().HeaderWidgets(
		widgets.New(StockLevels{}).
			On(widgets.PageIndex).
			VisibleFor(policies.CreateProduct).
			Poll(time.Minute),
	)
}

//#endregion widgets/dashboards/widgets-3
