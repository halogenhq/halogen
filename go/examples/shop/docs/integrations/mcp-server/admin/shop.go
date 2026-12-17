package admin

import (
	"halogenhq.dev/halogen"

	"shop/admin"
	"shop/models"
)

// Resource is a resource of the records M in this package's panel.
type Resource[M any] = halogen.Resource[M, models.User]

var (
	// AccessTokens is Shop's own.
	AccessTokens = admin.AccessTokens
	// Orders are Shop's own, which AI clients read, ship and delete.
	Orders = admin.Orders
	// Customers are Shop's own.
	Customers = admin.Customers
	// OrderItems are Shop's own.
	OrderItems = admin.OrderItems
	// Products are Shop's own.
	Products = admin.Products
	// Categories are Shop's own.
	Categories = admin.Categories
	// Tags are Shop's own.
	Tags = admin.Tags
	// Notifications are Shop's own.
	Notifications = admin.Notifications
)
