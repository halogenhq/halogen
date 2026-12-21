// Package admin holds the order's column on New York time for
// docs/panels/languages.md.
package admin

//#region panels/languages/time-zones-4
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Placed shows when the order was placed, on New York time.
func Placed(o *models.Order) *table.TextColumn {
	return table.NewTextColumn(&o.PlacedAt).DateTime().Timezone("America/New_York")
}

//#endregion panels/languages/time-zones-4
