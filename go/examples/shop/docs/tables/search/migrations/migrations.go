// Package migrations holds the search indexes of the Go edition's page
// "Search a table" (docs/go/tables/search.md).
package migrations

import "go.laravel.com/db"

// All creates the page's indexes, in order.
var All = []db.Migration{
	{Name: "2026_12_16_130000_index_customers_email_trigram", Run: indexCustomersEmailTrigram},
	{Name: "2026_12_16_130001_index_products_full_text", Run: indexProductsFullText},
	{Name: "2026_12_16_130002_store_products_search_vector", Run: storeProductsSearchVector},
}
