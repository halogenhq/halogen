// Package admin holds the polled products list and the live dashboard for
// docs/panels/realtime.md.
package admin

//#region panels/realtime/live-data-5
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

//#endregion panels/realtime/live-data-5
