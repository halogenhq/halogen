// Package widgets holds the formatter for docs/panels/languages.md.
package widgets

//#region panels/languages/time-zones-5
import (
	"context"

	"halogenhq.dev/halogen/i18n"

	"shop/models"
)

// PlacedOn returns the local calendar day the order was placed on, with
// English weekday and month names.
func PlacedOn(ctx context.Context, order *models.Order) string {
	return order.PlacedAt.In(i18n.Timezone(ctx)).Format("Monday 2 January")
}

//#endregion panels/languages/time-zones-5
