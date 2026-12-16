// Package admin holds the orders' lines that the palette finds under their
// order, of the Go edition's page "Make records findable from global search"
// (docs/go/resources/global-search.md).
package admin

import (
	"halogenhq.dev/halogen"

	"shop/models"
)

var panels = halogen.For[models.User]()

type (
	// Resource is a resource of the records M in this package's panel.
	Resource[M any] = halogen.Resource[M, models.User]
	// Policy is what the panel's users may do with the records M.
	Policy[M any] = halogen.Policy[M, models.User]
)
