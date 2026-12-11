// Package widgets holds the formatter of the Go edition's page "Configure
// time zones and formatting" (docs/go/panels/time-zones.md).
package widgets

//#region panels/time-zones/5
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

//#endregion panels/time-zones/5
