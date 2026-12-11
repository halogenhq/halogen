// Package admin holds the order's column on New York time of the Go
// edition's page "Configure time zones and formatting"
// (docs/go/panels/time-zones.md).
package admin

//#region panels/time-zones/4
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Placed shows when the order was placed, on New York time.
func Placed(o *models.Order) *table.TextColumn {
	return table.NewTextColumn(&o.PlacedAt).DateTime().Timezone("America/New_York")
}

//#endregion panels/time-zones/4
