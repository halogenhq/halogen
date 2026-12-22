package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region infolists/icon-entry/8

// OrderStatusInfolist shows an order's status as an icon with its name.
func OrderStatusInfolist(o *models.Order) *entries.Infolist {
	var icons []schema.ValueIcon
	var colors []schema.ValueColor
	var labels []i18n.ValueLabel
	for _, status := range models.OrderStatuses {
		icons = append(icons, table.ValueIcon(status, status.Icon()))
		colors = append(colors, table.ValueColor(status, status.Color()))
		labels = append(labels, table.ValueLabel(status, status.Label()))
	}

	return entries.New(
		entries.NewIconEntry(&o.Status).
			Icons(icons...).
			Colors(colors...).
			Labels(labels...),
	)
}

//#endregion infolists/icon-entry/8
