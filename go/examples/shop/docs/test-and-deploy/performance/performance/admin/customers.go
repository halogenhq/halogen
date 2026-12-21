// Package admin holds the examples for docs/test-and-deploy/performance.md.
package admin

//#region test-and-deploy/performance/performance-1
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CustomerTable searches and sorts customers by name, and counts 10,000 of
// them at most.
func CustomerTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Searchable().Sortable()).
		CountLimit(10_000)
}

//#endregion test-and-deploy/performance/performance-1
