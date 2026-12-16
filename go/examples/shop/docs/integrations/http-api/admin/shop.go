package admin

import (
	"halogenhq.dev/halogen"

	"shop/admin"
	"shop/models"
)

// Resource is a resource of the records M in this package's panels.
type Resource[M any] = halogen.Resource[M, models.User]

var (
	// AccessTokens is Shop's own.
	AccessTokens = admin.AccessTokens
	// Customers are Shop's own.
	Customers = admin.Customers
)
