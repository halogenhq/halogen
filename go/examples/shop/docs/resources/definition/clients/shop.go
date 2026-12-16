package admin

import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// Resource is a resource of the records M in this package's panels.
type Resource[M any] = halogen.Resource[M, models.User]
