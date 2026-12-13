package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// sales is a group of the sidebar, as Shop's admin package declares it.
const sales = "Sales"

// Shop's own declarations, as a reader's admin package holds them.

func Orders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

func Customers() *halogen.Resource[models.Customer, models.User] { return shop.Customers() }

func Products() *halogen.Resource[models.Product, models.User] { return shop.Products() }

func Categories() *halogen.Resource[models.Category, models.User] { return shop.Categories() }
