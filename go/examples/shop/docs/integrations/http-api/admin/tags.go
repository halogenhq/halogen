package admin

import (
	"halogenhq.dev/halogen/api"

	access "shop/docs/integrations/resource-access/admin"
	"shop/models"
)

// TaggableProducts lets a script tag the products.
func TaggableProducts() *Resource[models.Product] {
	//#region integrations/http-api/relationships
	return Products().
		RelationManagers(access.TagsManager()).
		API(func(p *models.Product) *api.Access {
			return api.NewReadAccess().RelationManager(&p.Tags)
		})
	//#endregion integrations/http-api/relationships
}
