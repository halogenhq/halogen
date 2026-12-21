package admin

import (
	"halogenhq.dev/halogen"

	"shop/models"
)

var panels = halogen.For[models.User]()

type (
	// Resource is a resource of the records M in Shop's panel.
	Resource[M any] = halogen.Resource[M, models.User]
	// Policy is what Shop's team may do with the records M.
	Policy[M any] = halogen.Policy[M, models.User]
)
