package admin

import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// Shop's own declarations, as a reader's admin package holds them.

var panels = halogen.For[models.User]()

const catalog = "Catalog"
