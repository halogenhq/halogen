package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrderStatusInfolist shows where an order is on its way as an icon in its
// status's color, named by the status.
func OrderStatusInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/8
		entries.NewIconEntry(&o.Status).
			Icons(orderStatusIcons()...).
			Colors(orderStatusColors()...).
			Labels(orderStatusLabels()...),
		//#endregion infolists/icon-entry/8
	)
}

// orderStatusIcons are the icons of the order's statuses.
func orderStatusIcons() []schema.ValueIcon {
	icons := make([]schema.ValueIcon, 0, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		icons = append(icons, table.ValueIcon(status, status.Icon()))
	}

	return icons
}

// orderStatusColors are the colors of the order's statuses.
func orderStatusColors() []schema.ValueColor {
	colors := make([]schema.ValueColor, 0, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		colors = append(colors, table.ValueColor(status, status.Color()))
	}

	return colors
}

// orderStatusLabels are the words of the order's statuses.
func orderStatusLabels() []i18n.ValueLabel {
	labels := make([]i18n.ValueLabel, 0, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		labels = append(labels, table.ValueLabel(status, status.Label()))
	}

	return labels
}
