package admin

import (
	"halogenhq.dev/halogen"

	"shop/models"
)

var panels = halogen.For[models.User]()
