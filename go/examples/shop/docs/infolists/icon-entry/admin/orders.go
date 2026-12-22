package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

//#region infolists/icon-entry/8

// OrderStatusInfolist shows an order's status as an icon with its name.
func OrderStatusInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewIconEntry(&o.Status).
			EnumIcons(models.OrderStatuses...).
			EnumColors(models.OrderStatuses...).
			EnumLabels(models.OrderStatuses...),
	)
}

//#endregion infolists/icon-entry/8
