package admin

//#region integrations/http-api/6
import (
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"

	"shop/admin"
	"shop/models"
)

// Products lets the marketplace feed read its own shape of the catalog and
// write the prices alone.
func Products() *Resource[models.Product] {
	return admin.Products().API(func(*models.Product) *api.Access {
		return api.NewReadAccess().
			Update().
			Representation(func(p *models.Product) ProductFeedItem {
				return ProductFeedItem{SKU: p.SKU, Name: p.Name, Price: p.Price, InStock: p.Stock > 0}
			}).
			Input(func(update PriceUpdate, data *form.FormData[models.Product]) {
				data.Set(&data.Record().Price, update.Price)
			})
	})
}

//#endregion integrations/http-api/6
