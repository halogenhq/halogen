package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
	"shop/policies"
)

//#region resources/widgets/3

// AdminProducts shows the stock levels above the list to the users whom
// CreateProduct allows, the admins, and reloads them every minute.
func AdminProducts() *halogen.Resource[models.Product, models.User] {
	return Products().HeaderWidgets(
		widgets.New(StockLevels{}).
			On(halogen.WidgetPageIndex).
			VisibleFor(policies.CreateProduct).
			Poll(time.Minute),
	)
}

//#endregion resources/widgets/3
