package admin

//#region integrations/http-api/feed
import "go.laravel.com/numeric"

// ProductFeedItem is what the marketplace feed reads of a product.
type ProductFeedItem struct {
	SKU     string          `json:"sku"`
	Name    string          `json:"name"`
	Price   numeric.Decimal `json:"price"`
	InStock bool            `json:"in_stock"`
}

// PriceUpdate is what the marketplace feed writes of a product.
type PriceUpdate struct {
	Price numeric.Decimal `json:"price"`
}

//#endregion integrations/http-api/feed
