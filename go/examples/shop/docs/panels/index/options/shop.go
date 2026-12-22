package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// Shop's own declarations, as a reader's admin package holds them.

func ShopDashboard() halogen.DashboardPage[models.User] { return shop.ShopDashboard() }

func Orders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

func SettingsPage() *halogen.Page[shop.StoreSettings, models.User] { return shop.SettingsPage() }
