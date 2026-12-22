package admin

import (
	"halogenhq.dev/halogen"

	"shop/admin"
	"shop/models"
)

// Resource is a resource of the records M in this package's panel.
type Resource[M any] = halogen.Resource[M, models.User]

var (
	// Customers are Shop's own.
	Customers = admin.Customers
	// Products are Shop's own.
	Products = admin.Products
	// Categories are Shop's own.
	Categories = admin.Categories
)
