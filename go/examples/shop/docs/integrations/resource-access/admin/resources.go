// Package admin holds the samples of docs/ai-and-api/resource-access.md.
package admin

import (
	"halogenhq.dev/halogen/ai"

	"shop/models"
)

//#region integrations/resource-access/writes

func categories() *Resource[models.Category] {
	return Categories().AI(func(*models.Category) *ai.Access {
		return ai.NewReadAccess().Create().Update()
	})
}

//#endregion integrations/resource-access/writes

//#region integrations/resource-access/closed

func customers() *Resource[models.Customer] {
	return Customers().AI(func(*models.Customer) *ai.Access {
		return ai.NewAccess()
	})
}

//#endregion integrations/resource-access/closed
