// Package admin holds the sample of the Go edition's page "Where a panel
// spends its time" (docs/go/concepts/performance.md).
package admin

//#region concepts/performance/1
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

//#endregion concepts/performance/1
