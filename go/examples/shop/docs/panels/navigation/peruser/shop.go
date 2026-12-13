package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// The groups of the sidebar, as Shop's admin package declares them.
const (
	sales   = "Sales"
	catalog = "Catalog"
)

// Shop's own declarations, as a reader's admin package holds them.

func ShopDashboard() *halogen.Dashboard[models.User, struct{}] { return shop.ShopDashboard() }

func Orders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

func Customers() *halogen.Resource[models.Customer, models.User] { return shop.Customers() }

func Products() *halogen.Resource[models.Product, models.User] { return shop.Products() }

func Categories() *halogen.Resource[models.Category, models.User] { return shop.Categories() }
