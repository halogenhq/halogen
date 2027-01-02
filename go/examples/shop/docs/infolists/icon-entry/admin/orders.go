package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// NoteStatusInfolist marks an open order with a note in the place of its
// status's icon.
func NoteStatusInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/of-record
		// An open order with a note shows a red speech bubble.
		entries.NewIconEntry(&o.Status).
			EnumIcons(models.OrderStatuses...).
			EnumColors(models.OrderStatuses...).
			EnumLabels(models.OrderStatuses...).
			IconFunc(func(order *models.Order) schema.Icon {
				if order.Status.IsOpen() && order.Notes != nil {
					return schema.IconMessageSquare
				}

				return ""
			}).
			ColorFunc(func(order *models.Order) schema.Color {
				if order.Status.IsOpen() && order.Notes != nil {
					return schema.ColorDanger
				}

				return ""
			}),
		//#endregion infolists/icon-entry/of-record
	)
}
