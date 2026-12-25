// Package admin holds the first sample of docs/ai-and-api/resource-access.md.
package admin

import (
	"halogenhq.dev/halogen"

	"shop/admin"
	"shop/models"
)

var panels = halogen.For[models.User]()

type (
	// MarkAsShipped is Shop's own.
	MarkAsShipped = admin.MarkAsShipped
	// MarkSelectedAsShipped is Shop's own.
	MarkSelectedAsShipped = admin.MarkSelectedAsShipped
)
