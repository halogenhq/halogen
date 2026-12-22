// Package admin holds the examples for docs/test-and-deploy/performance.md.
package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region test-and-deploy/performance/large-tables-2

// CappedCustomers counts 10,000 customers at most.
func CappedCustomers(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).CountLimit(10_000)
}

//#endregion test-and-deploy/performance/large-tables-2

//#region test-and-deploy/performance/large-tables-4

// CustomersByEmail finds any part of an email through a trigram index.
func CustomersByEmail(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Email).Searchable()).
		SearchMode(schema.SearchModeTrigram)
}

//#endregion test-and-deploy/performance/large-tables-4

//#region test-and-deploy/performance/large-tables-5

// CustomersAfterThePage loads the customers once the page shows.
func CustomersAfterThePage(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Email).Searchable()).
		CountLimit(10_000).
		LazyLoaded()
}

//#endregion test-and-deploy/performance/large-tables-5

// LazyAndInfinite loads its customers after the page and appends the next
// ones, which the panel refuses at boot.
func LazyAndInfinite(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Email)).LazyLoaded().InfiniteScroll()
}
