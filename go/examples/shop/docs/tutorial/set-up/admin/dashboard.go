// Package admin holds the empty dashboard from Set up the shop.
package admin

//#region tutorial/set-up/12
import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// ShopDashboard opens at the root of the panel.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return halogen.NewDashboard[models.User, struct{}]("")
}

//#endregion tutorial/set-up/12
