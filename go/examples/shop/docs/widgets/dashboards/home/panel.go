// Package admin sets the home URL in docs/widgets/dashboards.md.
package admin

//#region widgets/dashboards/9
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/models"
)

// OrdersHome sends the panel's home visits to the orders list.
func OrdersHome(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.HomeURLFunc(func(ctx context.Context, _ *models.User) (string, error) {
		return Orders().IndexURL(ctx)
	})
}

//#endregion widgets/dashboards/9
