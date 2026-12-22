package admin

//#region integrations/http-api/7
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/api"

	"shop/models"
	"shop/policies"
)

// Integrations serves the orders and the products to scripts alone, at
// /integrations/api, with no page, login or asset.
func Integrations() *halogen.Panel[models.User] {
	return halogen.NewPanel("integrations", policies.ViewPanel).
		WithoutUI().
		AccessTokens(AccessTokens).
		API(api.New()).
		DatabaseNotifications(Notifications).
		Resources(orders(), Customers(), OrderItems(), products(), Categories())
}

//#endregion integrations/http-api/7
