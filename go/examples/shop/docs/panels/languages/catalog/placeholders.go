package admin

//#region panels/languages/catalog-label-with
import (
	"context"

	"halogenhq.dev/halogen/i18n"

	"shop/models"
)

type StockText string

const (
	StockTextSKU      StockText = "sku"
	StockTextLowStock StockText = "low_stock"
)

var Stock = i18n.NewCatalog("stock", StockTextSKU, StockTextLowStock).
	Messages("en", []byte(`{"sku": "SKU :code", "low_stock.one": ":count unit left", "low_stock.other": ":count units left"}`)).
	Messages("es", []byte(`{"sku": "Referencia :code", "low_stock.one": "Queda :count unidad", "low_stock.other": "Quedan :count unidades"}`))

// labels are the labels that a page translates as it renders.
func labels(product *models.Product) []i18n.Label {
	return []i18n.Label{
		Stock.LabelWith(StockTextSKU, map[string]string{"code": product.SKU}),
		Stock.LabelCount(StockTextLowStock, 3, nil),
	}
}

//#endregion panels/languages/catalog-label-with

//#region panels/languages/catalog-message-with

func sku(ctx context.Context, product *models.Product) string {
	return Stock.MessageWith(ctx, StockTextSKU, map[string]string{"code": product.SKU})
}

//#endregion panels/languages/catalog-message-with

var _, _ = labels, sku
