// Package admin holds the polled products list and the live dashboard of the
// Go edition's page "Keep lists, records and widgets live"
// (docs/go/realtime/live-data.md).
package admin

//#region realtime/live-data/5
import (
	"time"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// ProductsTable is the products list, whose stock the warehouse's own system
// changes.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name), table.NewTextColumn(&p.Stock)).
		Poll(30 * time.Second).
		PollingToggle()
}

//#endregion realtime/live-data/5
