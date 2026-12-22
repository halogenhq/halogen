package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// ShelfIconInfolist draws the icon that a category stores.
func ShelfIconInfolist(c *models.Category) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/stored
		entries.NewIconEntry(&c.Icon),
		//#endregion infolists/icon-entry/stored
	)
}
