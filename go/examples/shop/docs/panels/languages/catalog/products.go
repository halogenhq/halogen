// Package admin holds Shop's own catalog of the Go edition's page "Translate
// a panel" (docs/go/panels/languages.md).
package admin

//#region panels/languages/9
import (
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// ShopText is a key of the words that Shop's pages show beside Halogen's
// messages.
type ShopText string

const (
	ShopTextInStock  ShopText = "in_stock"
	ShopTextLowStock ShopText = "low_stock"
)

// Text is Shop's catalog, in English and Spanish.
var Text = i18n.NewCatalog("shop", ShopTextInStock, ShopTextLowStock).
	Messages("en", []byte(`{"in_stock": "In stock", "low_stock.one": ":count unit left", "low_stock.other": ":count units left"}`)).
	Messages("es", []byte(`{"in_stock": "En existencias", "low_stock.one": "Queda :count unidad", "low_stock.other": "Quedan :count unidades"}`))

func productsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Stock).Label(Text.Label(ShopTextInStock)))
}

//#endregion panels/languages/9
