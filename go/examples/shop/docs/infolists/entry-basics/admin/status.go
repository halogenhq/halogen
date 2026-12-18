package admin

//#region infolists/entry-basics/13
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// StatusInfolist shows an order's status as a badge, with Mark as shipped
// beside it.
func StatusInfolist(o *models.Order) *entries.Infolist {
	labels := make([]i18n.ValueLabel, 0, len(models.OrderStatuses))
	colors := make([]schema.ValueColor, 0, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		labels = append(labels, table.ValueLabel(status, status.Label()))
		colors = append(colors, table.ValueColor(status, status.Color()))
	}

	return entries.New(
		entries.NewTextEntry(&o.Status).
			Badge().
			Labels(labels...).
			Colors(colors...).
			SuffixAction[MarkAsShipped](),
	)
}

//#endregion infolists/entry-basics/13
