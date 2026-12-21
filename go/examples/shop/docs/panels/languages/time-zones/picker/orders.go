// Package admin holds the order's picker on New York time for
// docs/panels/languages.md.
package admin

//#region panels/languages/time-zones-3
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// PlacedAt is the order's placing time, picked on New York time.
func PlacedAt(o *models.Order) *form.DateTimePicker {
	return form.NewDateTimePicker(&o.PlacedAt).Timezone("America/New_York").Required()
}

//#endregion panels/languages/time-zones-3
